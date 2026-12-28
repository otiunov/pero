//! The error format: the codes, the error of a command and the error of a client.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The most characters that `ApiError::new` keeps of a message.
pub const MAX_MESSAGE_CHARS: usize = 512;

/// The kind of a failure. The table of the module documentation gives the text and the
/// status of each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// The body is not a request of the command: not JSON, not an object, an unknown or a
    /// missing member, a value of the wrong type, or a rule of `Command::validate`.
    BadRequest,
    /// The daemon cannot tell who is calling.
    Unauthenticated,
    /// The caller sees the space, and its level there is below the level of the command.
    Forbidden,
    /// What the request names does not exist, or the caller may not see it: a space, a
    /// workflow, a run, a step, an attempt, a log.
    NotFound,
    /// The path names no command.
    UnknownCommand,
    /// The path names a command and the method is not `POST`.
    MethodNotAllowed,
    /// The state of what the request names does not allow the command now.
    Conflict,
    /// The body has more than `MAX_REQUEST_BYTES` bytes.
    TooLarge,
    /// The request was read, and one of its values does not fit what it names.
    Invalid,
    /// The daemon failed, for example it could not read a state file.
    Internal,
    /// The daemon cannot serve the command now: it is starting or stopping.
    Unavailable,
}

impl ErrorCode {
    /// Every code, in the order of declaration.
    pub const ALL: [ErrorCode; 11] = [
        ErrorCode::BadRequest,
        ErrorCode::Unauthenticated,
        ErrorCode::Forbidden,
        ErrorCode::NotFound,
        ErrorCode::UnknownCommand,
        ErrorCode::MethodNotAllowed,
        ErrorCode::Conflict,
        ErrorCode::TooLarge,
        ErrorCode::Invalid,
        ErrorCode::Internal,
        ErrorCode::Unavailable,
    ];

    /// The text of the code, as JSON writes it.
    pub const fn as_str(self) -> &'static str {
        match self {
            ErrorCode::BadRequest => "bad_request",
            ErrorCode::Unauthenticated => "unauthenticated",
            ErrorCode::Forbidden => "forbidden",
            ErrorCode::NotFound => "not_found",
            ErrorCode::UnknownCommand => "unknown_command",
            ErrorCode::MethodNotAllowed => "method_not_allowed",
            ErrorCode::Conflict => "conflict",
            ErrorCode::TooLarge => "too_large",
            ErrorCode::Invalid => "invalid",
            ErrorCode::Internal => "internal",
            ErrorCode::Unavailable => "unavailable",
        }
    }

    /// The HTTP status of an answer with this code.
    pub const fn status(self) -> u16 {
        match self {
            ErrorCode::BadRequest => 400,
            ErrorCode::Unauthenticated => 401,
            ErrorCode::Forbidden => 403,
            ErrorCode::NotFound | ErrorCode::UnknownCommand => 404,
            ErrorCode::MethodNotAllowed => 405,
            ErrorCode::Conflict => 409,
            ErrorCode::TooLarge => 413,
            ErrorCode::Invalid => 422,
            ErrorCode::Internal => 500,
            ErrorCode::Unavailable => 503,
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a command failed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, thiserror::Error)]
#[serde(deny_unknown_fields)]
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
    pub fn new(code: ErrorCode, message: impl Into<String>) -> ApiError {
        let mut message = message.into();
        if let Some((end, _)) = message.char_indices().nth(MAX_MESSAGE_CHARS) {
            message.truncate(end);
        }
        ApiError { code, message }
    }

    /// `self.code.status()`.
    pub const fn status(&self) -> u16 {
        self.code.status()
    }
}

/// The body of an answer that is not a success.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ErrorBody {
    /// Why the command failed.
    pub error: ApiError,
}

/// Why a client has no answer of a command.
#[derive(Debug, thiserror::Error)]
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
        /// Why the body does not read.
        #[source]
        source: serde_json::Error,
    },
}
