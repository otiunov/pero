//! API request and response types, and the interface between the API server and the engine
//! side. Owned by task 013-contracts-api.
//!
//! # The protocol
//!
//! A command is called with `POST /v1/<name>` ([`API_METHOD`], [`API_PREFIX`]) and one JSON
//! object as the body: the request type of the command, a type that implements [`Command`].
//! Nothing is passed in the path or in a query. A body of zero bytes is read as `{}`, and a
//! body has at most [`MAX_REQUEST_BYTES`] bytes. A success is the status [`STATUS_OK`] with
//! the answer type of the command as a JSON object. An answer that is not a success has the
//! status of its error code and the body `{"error":{"code":"…","message":"…"}}`
//! ([`ErrorBody`], [`ApiError`], [`ErrorCode`]).
//!
//! [`COMMANDS`] lists every command with its name, whether it is read-only, the level it
//! needs and its two schemas. The server and the clients share four functions on bytes in
//! memory: [`route`] finds the command of a request, [`decode_request`] reads a request,
//! [`encode_response`] writes an answer and [`decode_response`] reads one. A client writes a
//! request with `serde_json::to_vec` and takes the path from [`command_path`]. Requests and
//! answers are read strictly: an unknown member is an error.
//!
//! The module does no input or output, reads no clock and does not use Tokio.
//!
//! # What the server does with a request
//!
//! 1. It calls [`route`] with the method and the request target as they stand in the request
//!    line, and answers an error with [`encode_error`].
//! 2. It builds the [`Caller`] from the peer of the connection: [`Caller::Local`] with the
//!    user id that the operating system reports. Without a user id it answers
//!    `unauthenticated` and calls no backend.
//! 3. It reads at most [`MAX_REQUEST_BYTES`] bytes of the body and answers a longer body with
//!    `too_large`. It does not look at the `Content-Type` of a request.
//! 4. It gives the body to [`decode_request`]. On an error it answers with [`encode_error`]
//!    and calls no backend; otherwise it calls [`Handle::handle`] of the backend and answers
//!    with [`encode_response`].
//! 5. The status and the body of the answer are exactly what these functions returned, with
//!    the header `Content-Type: application/json`, and `Allow: POST` with the code
//!    `method_not_allowed`. A failure of the server itself is answered in the same format,
//!    with the code `internal` or `unavailable`.
//!
//! # The order of the checks of a backend
//!
//! The engine side authenticates and authorizes; the server passes only the [`Caller`]. A
//! backend checks in this order, and the first check that fails gives the answer:
//!
//! 1. Who is calling. Without an identity: `unauthenticated`.
//! 2. Whether the caller sees the space that [`Command::space`] names. A space that does not
//!    exist and a space in which the caller has no level are both answered `not_found`, with
//!    the same message.
//! 3. Whether the level of the caller in that space reaches [`Command::LEVEL`]. If not:
//!    `forbidden`.
//! 4. Whether what the request names exists (`not_found`), then whether its values fit what
//!    it names (`invalid`), then whether the state allows the command (`conflict`).
//!
//! A command that is answered with an error other than `internal` has changed nothing. A
//! command that is answered with a success has recorded its effect before the answer is
//! sent; it does not wait for a run or a step to finish. A backend may rely on
//! [`Command::validate`]: it gets only requests that [`decode_request`] returned.
//!
//! # The error codes
//!
//! | Code | Status | Meaning |
//! | --- | --- | --- |
//! | `bad_request` | 400 | The body is not a request of the command |
//! | `unauthenticated` | 401 | The daemon cannot tell who is calling |
//! | `forbidden` | 403 | The caller sees the space, and its level there is too low |
//! | `not_found` | 404 | What the request names does not exist, or the caller may not see it |
//! | `unknown_command` | 404 | The path names no command |
//! | `method_not_allowed` | 405 | The path names a command and the method is not `POST` |
//! | `conflict` | 409 | The state of what the request names does not allow the command now |
//! | `too_large` | 413 | The body has more than [`MAX_REQUEST_BYTES`] bytes |
//! | `invalid` | 422 | The request was read, and one of its values does not fit what it names |
//! | `internal` | 500 | The daemon failed |
//! | `unavailable` | 503 | The daemon cannot serve the command now |
//!
//! # The run commands
//!
//! `run_start`, `run_rerun`, `run_resume` and `run_cancel` need the level `member` and answer
//! with a [`RunResponse`]; `run_list`, `run_show` and `run_log` are read-only and need the
//! level `reader`. A run is named by its space, its workflow and its run id. The run list is
//! newest first, in the order of [`RunRef::list_order`], with at most
//! [`RunListRequest::effective_limit`] runs in an answer. `run_log` serves the tail, the
//! search and following: without `after` the answer holds the end of the log, with `after`
//! the entries from that position on, and both are limited by one [`LogBudget`]. It never
//! waits for output: a client follows a log by asking again with the `next` of the answer
//! before, and has the whole log when an answer has `ended` true and `more` false.

mod access;
mod backend;
mod codec;
mod command;
mod error;
mod log;
mod requests;
mod run;
#[cfg(test)]
mod tests;

pub use access::{AccessLevel, Caller};
pub use backend::{Handle, RunBackend};
pub use codec::{decode_request, decode_response, encode_error, encode_response};
pub use command::{
    API_METHOD, API_PREFIX, COMMANDS, Command, CommandInfo, MAX_REQUEST_BYTES, STATUS_OK, command,
    command_path, route,
};
pub use error::{ApiError, ErrorBody, ErrorCode, MAX_MESSAGE_CHARS, ResponseError};
pub use log::{
    DEFAULT_LOG_BYTES, DEFAULT_LOG_LIMIT, LogBudget, LogItem, MAX_LOG_BYTES, MAX_LOG_LIMIT,
    RunLogRequest, RunLogResponse, log_entry_bytes,
};
pub use requests::{
    DEFAULT_RUN_LIST_LIMIT, MAX_RUN_LIST_LIMIT, RunCancelRequest, RunListRequest, RunListResponse,
    RunRerunRequest, RunResponse, RunResumeRequest, RunShowRequest, RunStartRequest,
};
pub use run::{RunDetail, RunRef, RunSummary, StepView};
