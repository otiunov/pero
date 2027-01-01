//! The shape of a message, the two eras, and the answers that need no daemon.
//!
//! A message of the protocol is read as a `serde_json::Value` and never as a type that
//! rejects unknown members: the protocol leaves `params`, `_meta` and a result open on
//! purpose, so a member that the bridge does not know is ignored and is no error.

use serde_json::{Map, Value};

use super::tools;
use super::{
    CACHE_TTL_MS, INSTRUCTIONS, LEGACY_VERSIONS, MAX_MESSAGE_BYTES, MODERN_VERSION, SERVER_NAME,
    SHOWN_CHARS, SUPPORTED_VERSIONS,
};
use crate::cli::VERSION;
use crate::client::Client;

/// The member of `_meta` that makes a request modern.
const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
/// The member of `_meta` that holds the capabilities of the client.
const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
/// The member of `_meta` of a modern result that holds the information about the server.
const SERVER_INFO_KEY: &str = "io.modelcontextprotocol/serverInfo";
/// The member of `_meta` of the acknowledgement that holds the `id` of the request.
const SUBSCRIPTION_KEY: &str = "io.modelcontextprotocol/subscriptionId";

/// The line that is written when not even the error `Internal error` with the `id` of its
/// request could be written as JSON. Nothing makes that happen; it keeps `encode` total.
const UNWRITTEN: &[u8] = br#"{"jsonrpc":"2.0","error":{"code":-32603,"message":"Internal error"}}"#;

/// An object with these members.
pub(crate) fn object<const N: usize>(members: [(&str, Value); N]) -> Map<String, Value> {
    members
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

/// The first `SHOWN_CHARS` characters of a text.
pub(crate) fn shown(text: &str) -> &str {
    match text.char_indices().nth(SHOWN_CHARS) {
        Some((end, _)) => text.get(..end).unwrap_or(text),
        None => text,
    }
}

/// An error of the protocol: a row of the table of errors.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Fault {
    code: i64,
    message: String,
    data: Option<Value>,
}

impl Fault {
    fn new(code: i64, message: &str) -> Fault {
        Fault {
            code,
            message: message.to_owned(),
            data: None,
        }
    }

    fn parse() -> Fault {
        Fault::new(-32700, "Parse error")
    }

    fn long() -> Fault {
        Fault::new(
            -32600,
            &format!("Invalid Request: the message has more than {MAX_MESSAGE_BYTES} bytes"),
        )
    }

    fn request() -> Fault {
        Fault::new(-32600, "Invalid Request")
    }

    fn method() -> Fault {
        Fault::new(-32601, "Method not found")
    }

    fn params() -> Fault {
        Fault::new(-32602, "Invalid params: params must be an object")
    }

    fn meta() -> Fault {
        Fault::new(-32602, "Invalid params: _meta must be an object")
    }

    fn version_type() -> Fault {
        Fault::new(
            -32602,
            "Invalid params: the protocol version must be a string",
        )
    }

    fn version_missing() -> Fault {
        Fault::new(-32602, "Invalid params: the protocol version is missing")
    }

    fn capabilities() -> Fault {
        Fault::new(
            -32602,
            "Invalid params: the client capabilities must be an object",
        )
    }

    fn cursor() -> Fault {
        Fault::new(
            -32602,
            "Invalid params: the cursor is not one of this server",
        )
    }

    pub(crate) fn name() -> Fault {
        Fault::new(
            -32602,
            "Invalid params: the name of the tool must be a string",
        )
    }

    pub(crate) fn arguments() -> Fault {
        Fault::new(-32602, "Invalid params: arguments must be an object")
    }

    pub(crate) fn tool(name: &str) -> Fault {
        Fault::new(-32602, &format!("Unknown tool: {}", shown(name)))
    }

    fn unsupported(requested: &str) -> Fault {
        Fault {
            code: -32022,
            message: "Unsupported protocol version".to_owned(),
            data: Some(Value::Object(object([
                ("supported", versions(&SUPPORTED_VERSIONS)),
                ("requested", Value::from(shown(requested))),
            ]))),
        }
    }

    /// The one row for an answer that the bridge cannot write as JSON.
    pub(crate) fn internal() -> Fault {
        Fault::new(-32603, "Internal error")
    }
}

fn versions(list: &[&str]) -> Value {
    Value::Array(list.iter().map(|version| Value::from(*version)).collect())
}

/// One message that the bridge writes, with the usable `id` of the request it answers.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Answer {
    /// The `id` of the message that is answered, when it gave a usable one.
    pub(crate) id: Option<Value>,
    /// The message: a result, an error or the acknowledgement.
    pub(crate) message: Value,
}

impl Answer {
    fn result(id: &Value, result: Map<String, Value>) -> Answer {
        Answer {
            id: Some(id.clone()),
            message: Value::Object(object([
                ("jsonrpc", Value::from("2.0")),
                ("id", id.clone()),
                ("result", Value::Object(result)),
            ])),
        }
    }

    fn error(id: Option<&Value>, fault: Fault) -> Answer {
        let mut error = object([
            ("code", Value::from(fault.code)),
            ("message", Value::from(fault.message)),
        ]);
        if let Some(data) = fault.data {
            error.insert("data".to_owned(), data);
        }
        let mut message = object([("jsonrpc", Value::from("2.0"))]);
        if let Some(id) = id {
            message.insert("id".to_owned(), id.clone());
        }
        message.insert("error".to_owned(), Value::Object(error));
        Answer {
            id: id.cloned(),
            message: Value::Object(message),
        }
    }

    fn acknowledged(id: &Value) -> Answer {
        let params = object([
            (
                "_meta",
                Value::Object(object([(SUBSCRIPTION_KEY, id.clone())])),
            ),
            ("notifications", Value::Object(Map::new())),
        ]);
        Answer {
            id: Some(id.clone()),
            message: Value::Object(object([
                ("jsonrpc", Value::from("2.0")),
                (
                    "method",
                    Value::from("notifications/subscriptions/acknowledged"),
                ),
                ("params", Value::Object(params)),
            ])),
        }
    }

    /// The answer to a message of more than `MAX_MESSAGE_BYTES` bytes.
    pub(crate) fn too_long() -> Answer {
        Answer::error(None, Fault::long())
    }
}

/// The bytes of an answer, without a line feed. `write` writes a value as JSON.
///
/// This is the one place for an answer that cannot be written as JSON: the request is then
/// answered with `Internal error` and its `id`. `serde_json` writes every `Value` whose
/// numbers it has read or made itself, so nothing makes that happen.
pub(crate) fn encode(
    answer: &Answer,
    write: impl Fn(&Value) -> Result<Vec<u8>, serde_json::Error>,
) -> Vec<u8> {
    match write(&answer.message) {
        Ok(bytes) => bytes,
        Err(_) => {
            let internal = Answer::error(answer.id.as_ref(), Fault::internal());
            write(&internal.message).unwrap_or_else(|_| UNWRITTEN.to_vec())
        }
    }
}

/// A member that is there: `null` counts as a member that is not.
pub(crate) fn present<'a>(object: Option<&'a Map<String, Value>>, name: &str) -> Option<&'a Value> {
    object?.get(name).filter(|value| !value.is_null())
}

/// What one message is answered with, or `None` when nothing is written for it.
pub(crate) async fn answer(client: &Client, message: &[u8]) -> Option<Answer> {
    let Ok(value) = serde_json::from_slice::<Value>(message) else {
        return Some(Answer::error(None, Fault::parse()));
    };
    let Value::Object(message) = value else {
        return Some(Answer::error(None, Fault::request()));
    };
    let id = message
        .get("id")
        .filter(|id| id.is_string() || id.is_number());
    match message.get("method") {
        // An answer of the client.
        None if message.contains_key("result") || message.contains_key("error") => None,
        // A notification.
        Some(Value::String(_)) if !message.contains_key("id") => None,
        Some(Value::String(method)) => match id {
            Some(id) if message.get("jsonrpc").and_then(Value::as_str) == Some("2.0") => {
                Some(match request(client, method, &message).await {
                    Ok(Done::Result(result)) => Answer::result(id, result),
                    Ok(Done::Acknowledged) => Answer::acknowledged(id),
                    Err(fault) => Answer::error(Some(id), fault),
                })
            }
            _ => Some(Answer::error(id, Fault::request())),
        },
        _ => Some(Answer::error(id, Fault::request())),
    }
}

/// How a request ends when it is no error.
enum Done {
    /// A result, in the form of the era of the request.
    Result(Map<String, Value>),
    /// The acknowledgement of `subscriptions/listen`, which is never followed by a result.
    Acknowledged,
}

/// Answers a request. Its era is read from the request itself and from nothing else.
async fn request(
    client: &Client,
    method: &str,
    message: &Map<String, Value>,
) -> Result<Done, Fault> {
    let params = match present(Some(message), "params") {
        None => None,
        Some(Value::Object(params)) => Some(params),
        Some(_) => return Err(Fault::params()),
    };
    let meta = match present(params, "_meta") {
        None => None,
        Some(Value::Object(meta)) => Some(meta),
        Some(_) => return Err(Fault::meta()),
    };
    // A request is modern when `_meta` has the member of the version, whatever its value.
    let modern = match meta.and_then(|meta| meta.get(VERSION_KEY).map(|version| (meta, version))) {
        None => false,
        Some((meta, version)) => {
            let Some(version) = version.as_str() else {
                return Err(Fault::version_type());
            };
            if version != MODERN_VERSION {
                return Err(Fault::unsupported(version));
            }
            if !meta.get(CAPABILITIES_KEY).is_some_and(Value::is_object) {
                return Err(Fault::capabilities());
            }
            true
        }
    };
    let result = match (method, modern) {
        ("server/discover", true) => discovered(),
        ("subscriptions/listen", true) => return Ok(Done::Acknowledged),
        ("server/discover" | "subscriptions/listen", false) => {
            return Err(Fault::version_missing());
        }
        ("initialize", false) => initialized(params)?,
        ("ping", false) => Map::new(),
        ("tools/list", _) => listed(params, modern)?,
        ("tools/call", _) => tools::call(client, params).await?,
        _ => return Err(Fault::method()),
    };
    Ok(Done::Result(if modern { complete(result) } else { result }))
}

/// `{"name":"pero","version":"<VERSION>"}`.
fn info() -> Value {
    Value::Object(object([
        ("name", Value::from(SERVER_NAME)),
        ("version", Value::from(VERSION)),
    ]))
}

/// `{"tools":{}}`.
fn capabilities() -> Value {
    Value::Object(object([("tools", Value::Object(Map::new()))]))
}

/// The form of a modern result: two more members, `resultType` and `_meta`.
fn complete(mut result: Map<String, Value>) -> Map<String, Value> {
    result.insert("resultType".to_owned(), Value::from("complete"));
    result.insert(
        "_meta".to_owned(),
        Value::Object(object([(SERVER_INFO_KEY, info())])),
    );
    result
}

/// The two caching hints of the answers that depend on the binary alone.
fn cached(mut result: Map<String, Value>) -> Map<String, Value> {
    result.insert("ttlMs".to_owned(), Value::from(CACHE_TTL_MS));
    result.insert("cacheScope".to_owned(), Value::from("public"));
    result
}

fn discovered() -> Map<String, Value> {
    cached(object([
        ("supportedVersions", versions(&SUPPORTED_VERSIONS)),
        ("capabilities", capabilities()),
        ("instructions", Value::from(INSTRUCTIONS)),
    ]))
}

fn initialized(params: Option<&Map<String, Value>>) -> Result<Map<String, Value>, Fault> {
    let Some(asked) = params
        .and_then(|params| params.get("protocolVersion"))
        .and_then(Value::as_str)
    else {
        return Err(Fault::version_type());
    };
    let [newest, ..] = LEGACY_VERSIONS;
    let negotiated = if LEGACY_VERSIONS.contains(&asked) {
        asked
    } else {
        newest
    };
    Ok(object([
        ("protocolVersion", Value::from(negotiated)),
        ("capabilities", capabilities()),
        ("serverInfo", info()),
        ("instructions", Value::from(INSTRUCTIONS)),
    ]))
}

fn listed(params: Option<&Map<String, Value>>, modern: bool) -> Result<Map<String, Value>, Fault> {
    if present(params, "cursor").is_some() {
        return Err(Fault::cursor());
    }
    let tools = tools::list().map_err(|_| Fault::internal())?;
    let result = object([("tools", tools)]);
    Ok(if modern { cached(result) } else { result })
}
