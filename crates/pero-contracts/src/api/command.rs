//! Commands: the trait of a request type, the table of commands and the route of a request.

use schemars::{JsonSchema, Schema};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::access::AccessLevel;
use super::check::WorkflowCheckRequest;
use super::daemon::{
    DaemonReloadRequest, DaemonStatusRequest, SecretNamesRequest, SpaceVarsRequest,
};
use super::error::{ApiError, ErrorCode};
use super::log::RunLogRequest;
use super::requests::{
    RunCancelRequest, RunListRequest, RunRerunRequest, RunResumeRequest, RunShowRequest,
    RunStartRequest,
};
use super::workflow::{
    WorkflowApplyRequest, WorkflowDeleteRequest, WorkflowListRequest, WorkflowPauseRequest,
    WorkflowResumeRequest, WorkflowSchemaRequest, WorkflowShowRequest,
};
use crate::ids::SpaceName;

/// The path of a command is this text followed by the name of the command.
pub const API_PREFIX: &str = "/v1/";
/// The method of every command.
pub const API_METHOD: &str = "POST";
/// The status of an answer that is a success.
pub const STATUS_OK: u16 = 200;
/// The most bytes that the body of a request may have.
pub const MAX_REQUEST_BYTES: usize = 1_048_576;

/// The most characters of a request target that an error message of `route` shows.
const SHOWN_TARGET_CHARS: usize = 64;
/// The most characters of a method that an error message of `route` shows.
const SHOWN_METHOD_CHARS: usize = 16;

/// A command of the API. The type that implements it is the request of the command.
pub trait Command: Sized + Serialize + DeserializeOwned + JsonSchema {
    /// The answer of the command.
    type Response: Serialize + DeserializeOwned + JsonSchema;

    /// The name of the command: the last part of its path and the name of its MCP tool.
    const NAME: &'static str;

    /// True when the command changes nothing in the daemon and starts no process.
    const READ_ONLY: bool;

    /// The least level the caller needs in the space of the request. A request that is about
    /// no single space is about every space in which the caller has at least this level.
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
#[derive(Debug, Clone, Copy)]
pub struct CommandInfo {
    /// `Command::NAME`.
    pub name: &'static str,
    /// `Command::READ_ONLY`.
    pub read_only: bool,
    /// `Command::LEVEL`.
    pub level: AccessLevel,
    /// Gives the schema of the request: `schemars::schema_for!` of the request type.
    pub request_schema: fn() -> Schema,
    /// Gives the schema of the answer: `schemars::schema_for!` of `Command::Response`.
    pub response_schema: fn() -> Schema,
}

/// The schema of a type, generated with `schemars`.
fn schema_of<T: JsonSchema>() -> Schema {
    schemars::schema_for!(T)
}

impl CommandInfo {
    /// The entry of the command `C`.
    pub const fn of<C: Command>() -> CommandInfo {
        CommandInfo {
            name: C::NAME,
            read_only: C::READ_ONLY,
            level: C::LEVEL,
            request_schema: schema_of::<C>,
            response_schema: schema_of::<C::Response>,
        }
    }
}

/// Every command of the API, group by group: the seven run commands, the eight workflow
/// commands and the four daemon commands, in the order of the table of the module
/// documentation.
pub const COMMANDS: &[CommandInfo] = &[
    CommandInfo::of::<RunStartRequest>(),
    CommandInfo::of::<RunRerunRequest>(),
    CommandInfo::of::<RunResumeRequest>(),
    CommandInfo::of::<RunCancelRequest>(),
    CommandInfo::of::<RunListRequest>(),
    CommandInfo::of::<RunShowRequest>(),
    CommandInfo::of::<RunLogRequest>(),
    CommandInfo::of::<WorkflowListRequest>(),
    CommandInfo::of::<WorkflowShowRequest>(),
    CommandInfo::of::<WorkflowSchemaRequest>(),
    CommandInfo::of::<WorkflowCheckRequest>(),
    CommandInfo::of::<WorkflowApplyRequest>(),
    CommandInfo::of::<WorkflowDeleteRequest>(),
    CommandInfo::of::<WorkflowPauseRequest>(),
    CommandInfo::of::<WorkflowResumeRequest>(),
    CommandInfo::of::<DaemonStatusRequest>(),
    CommandInfo::of::<DaemonReloadRequest>(),
    CommandInfo::of::<SecretNamesRequest>(),
    CommandInfo::of::<SpaceVarsRequest>(),
];

/// The entry of the command with this name.
pub fn command(name: &str) -> Option<&'static CommandInfo> {
    COMMANDS.iter().find(|info| info.name == name)
}

/// The path of the command with this name: `API_PREFIX` and the name. The name is not checked.
pub fn command_path(name: &str) -> String {
    format!("{API_PREFIX}{name}")
}

/// The first `count` characters of a text.
fn first_chars(text: &str, count: usize) -> &str {
    match text.char_indices().nth(count) {
        Some((end, _)) => text.get(..end).unwrap_or(text),
        None => text,
    }
}

/// The command that a request with this method and this request target calls.
///
/// The target is checked first and compared byte for byte: when it is not the path of a
/// command, the error has the code `unknown_command`, whatever the method is. When it is and
/// the method is not exactly `POST`, the error has the code `method_not_allowed`.
pub fn route(method: &str, target: &str) -> Result<&'static CommandInfo, ApiError> {
    let Some(info) = target.strip_prefix(API_PREFIX).and_then(command) else {
        return Err(ApiError::new(
            ErrorCode::UnknownCommand,
            format!(
                "no command has the path {:?}",
                first_chars(target, SHOWN_TARGET_CHARS)
            ),
        ));
    };
    if method != API_METHOD {
        return Err(ApiError::new(
            ErrorCode::MethodNotAllowed,
            format!(
                "the command {} is called with {API_METHOD}, not with {:?}",
                info.name,
                first_chars(method, SHOWN_METHOD_CHARS)
            ),
        ));
    }
    Ok(info)
}
