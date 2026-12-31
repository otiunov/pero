//! API request and response types, and the interface between the API server and the engine
//! side. Owned by the tasks 013-contracts-api, which built the frame and the run commands, and
//! 016-contracts-api-workflows-daemon, which added the workflow and the daemon commands.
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
//! # The commands
//!
//! The nineteen commands, in the order of [`COMMANDS`]:
//!
//! | Name | Request type | Read-only | Level |
//! | --- | --- | --- | --- |
//! | `run_start` | [`RunStartRequest`] | no | `member` |
//! | `run_rerun` | [`RunRerunRequest`] | no | `member` |
//! | `run_resume` | [`RunResumeRequest`] | no | `member` |
//! | `run_cancel` | [`RunCancelRequest`] | no | `member` |
//! | `run_list` | [`RunListRequest`] | yes | `reader` |
//! | `run_show` | [`RunShowRequest`] | yes | `reader` |
//! | `run_log` | [`RunLogRequest`] | yes | `reader` |
//! | `workflow_list` | [`WorkflowListRequest`] | yes | `reader` |
//! | `workflow_show` | [`WorkflowShowRequest`] | yes | `reader` |
//! | `workflow_schema` | [`WorkflowSchemaRequest`] | yes | `reader` |
//! | `workflow_check` | [`WorkflowCheckRequest`] | no | `member` |
//! | `workflow_apply` | [`WorkflowApplyRequest`] | no | `member` |
//! | `workflow_delete` | [`WorkflowDeleteRequest`] | no | `member` |
//! | `workflow_pause` | [`WorkflowPauseRequest`] | no | `member` |
//! | `workflow_resume` | [`WorkflowResumeRequest`] | no | `member` |
//! | `daemon_status` | [`DaemonStatusRequest`] | yes | `reader` |
//! | `daemon_reload` | [`DaemonReloadRequest`] | no | `member` |
//! | `secret_names` | [`SecretNamesRequest`] | yes | `reader` |
//! | `space_vars` | [`SpaceVarsRequest`] | yes | `reader` |
//!
//! A read-only command changes nothing in the daemon and starts no process. `workflow_check`
//! accepts nothing and records nothing, and it is still not read-only, because it runs the
//! probe commands of the file it is given. A type that carries out all nineteen is a
//! [`Backend`]: a [`RunBackend`], a [`WorkflowBackend`] and a [`DaemonBackend`].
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
//! A request whose [`Command::space`] is `None` names no space, so the checks 2 and 3 have
//! nothing to refuse: the command is about every space in which the caller has at least
//! [`Command::LEVEL`], and about no other. It reads and changes nothing of another space, and
//! its answer holds nothing of one. Such a request is answered neither with `not_found` nor
//! with `forbidden` for want of a space: a caller who has that level in no space gets the
//! success that a daemon without spaces gives, with no workflows, no runs, no spaces and no
//! files. What belongs to no space is the same for every caller: the workflow schema, and
//! the version and the global load of `daemon_status`. This holds for `workflow_schema` and
//! `daemon_status`, and for `workflow_list`, `daemon_reload` and `run_list` without `space`.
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
//!
//! # The workflow commands
//!
//! `workflow_list`, `workflow_show` and `workflow_schema` are read-only and need the level
//! `reader`; `workflow_check`, `workflow_apply`, `workflow_delete`, `workflow_pause` and
//! `workflow_resume` need the level `member`. A workflow exists in a space when it has an
//! accepted version there, and a command that names a workflow that does not exist is
//! answered `not_found`.
//!
//! - `workflow_list` answers with [`WorkflowListResponse::new`] of one [`WorkflowSummary`]
//!   for every workflow of the space or, without one, of the spaces of the caller. The list
//!   is not paged and says nothing about runs.
//! - `workflow_show` answers with a [`WorkflowDetail`]: the summary, the definition as the
//!   daemon read it and the text of the accepted copy, byte for byte, so the hash of `yaml`
//!   is `summary.accepted.hash`.
//! - `workflow_schema` answers with the schema of a workflow file, the same for every caller.
//! - `workflow_check` runs the layers of the preflight check in the order of [`CheckLayer`],
//!   a layer only when every layer before it found nothing, the probes included, and answers
//!   when they have ended. A file with faults is a success: the answer is the
//!   [`CheckReport`] with its findings. `layers` lists the layers that were run; `commands`
//!   has every command of the workflow with the working directory it resolved to, and is
//!   empty when the environment layer was not run. No finding holds a secret value.
//! - `workflow_apply` and `workflow_delete` change workflows of API-managed spaces only. In
//!   a folder-managed space both are answered `conflict`, right after the access checks and
//!   before the file is read or the workflow is looked for.
//! - `workflow_apply` runs the first two layers on the file and never a probe. A file with
//!   findings is refused with [`CheckReport::refusal`], the code `invalid`, and nothing
//!   changes. Then, when `base_version` is given and is not the accepted version, also for
//!   a workflow that does not exist, the answer is `conflict`; the comparison and the change
//!   are one step. A file with a new hash becomes the next version, accepted by the caller
//!   through `apply`; the accepted bytes applied again keep the version, who accepted it
//!   and when, and take the `source_root` of the request. The answer is
//!   [`WorkflowApplyResponse::new`] of the version before and the version after.
//! - `workflow_delete` removes the accepted copy and the record. Runs that are under way
//!   finish, and the history stays. The answer names the version that was deleted.
//! - `workflow_pause` and `workflow_resume` work in both management modes and for a workflow
//!   without a schedule. A pause of a workflow whose last command was a pause succeeds and
//!   records nothing, and the same for a resume. The answer is the summary after the
//!   command. A pause stops the schedule only: it stops no run and refuses no `run_start`.
//!
//! The daemon starts runs of a workflow on its schedule exactly while
//! [`ScheduleStatus::new`] of its schedule, its paused state and the default of its space has
//! `active` true, so what an answer says about a schedule is what the scheduler does.
//!
//! # The daemon commands
//!
//! `daemon_status`, `secret_names` and `space_vars` are read-only and need the level
//! `reader`; `daemon_reload` needs the level `member`.
//!
//! - `daemon_status` answers with [`DaemonStatus::new`] of the version of the binary, the
//!   global load and one [`SpaceStatus`] for every space in which the caller has a level,
//!   with that level; this is how a client learns the spaces. The parent of a space is named
//!   only when the caller has a level in it too. A [`StepLoad`] counts every step that runs
//!   or waits under its limit, in whatever space, and is the same for every caller; a space
//!   lists every pool that its steps may name, the inherited ones included. Every build that
//!   serves [`API_PREFIX`] reads a request without a body and answers with an object whose
//!   member `version` is a string, so [`daemon_version`] reads the version of a daemon of
//!   another build.
//! - `daemon_reload` reads the workflow files of the folder-managed spaces of the command
//!   now; it does nothing in an API-managed space and does not read the configuration. A
//!   file that fails the file layer is rejected, and so is a path that the daemon could not
//!   read, a file or a folder. Several files of one space that name one workflow are all
//!   rejected, each with one finding for every other one. A file that alone names its
//!   workflow is left as it is when it is the accepted copy at the place of the record; with
//!   the accepted bytes at another place the record follows it and keeps its version; a new
//!   or changed file becomes the next version, accepted by the caller through `reload`. In
//!   the last two cases the environment layer is run first, and a file with findings is
//!   rejected; so is a file for whose workflow there is no next version number. A workflow
//!   whose record names a file is removed exactly when no file of the space names it and the
//!   file of its record is neither a rejected path nor below one. A record that names no
//!   file, as an apply leaves it, follows a file with its bytes like any other; its workflow
//!   is removed when no file names it and the reload rejected in that space neither a file
//!   in the file layer nor a path that it could not read. A rejected path changes nothing
//!   and removes nothing, and what the reload does never depends on the order in which it
//!   reads the files. A space that the daemon could not read at all is left as it is, with
//!   its folder as the one rejected path: that is no error of the command.
//! - The answer of a reload is [`DaemonReloadResponse::new`] of one [`ReloadedFile`] for
//!   every file that was accepted or rejected, one for every path that could not be read and
//!   one for every workflow that was removed, the entry of a file before the `removed`
//!   entries of the workflows read from it. The entry of a removed workflow whose record
//!   names no file has no `file`. A rejected path is part of a success and is listed by
//!   every reload until it is fixed, so an answer without a `rejected` entry means that the
//!   daemon could read those spaces and that their folders and accepted workflows agree.
//! - `secret_names` answers with the names of the secrets that a step of the space may name,
//!   those inherited from the parent included, and never with a value.
//! - `space_vars` answers with every variable that a step of the space receives and its
//!   value: the variables of the space, of its parent and those set for all spaces, where
//!   the nearer definition wins.

mod access;
mod backend;
mod check;
mod codec;
mod command;
mod daemon;
mod error;
mod log;
mod requests;
mod run;
#[cfg(test)]
mod tests;
mod workflow;
#[cfg(test)]
mod workflow_daemon_tests;

pub use access::{AccessLevel, Caller};
pub use backend::{Backend, DaemonBackend, Handle, RunBackend, WorkflowBackend};
pub use check::{CheckFinding, CheckLayer, CheckReport, CheckedCommand, WorkflowCheckRequest};
pub use codec::{decode_request, decode_response, encode_error, encode_response};
pub use command::{
    API_METHOD, API_PREFIX, COMMANDS, Command, CommandInfo, MAX_REQUEST_BYTES, STATUS_OK, command,
    command_path, route,
};
pub use daemon::{
    DaemonReloadRequest, DaemonReloadResponse, DaemonStatus, DaemonStatusRequest, ManagedBy,
    ReloadOutcome, ReloadedFile, SecretNamesRequest, SecretNamesResponse, SpaceStatus,
    SpaceVarsRequest, SpaceVarsResponse, StepLoad, daemon_version,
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
pub use workflow::{
    AcceptedVersion, ApplyOutcome, PauseChange, ScheduleStatus, WorkflowApplyRequest,
    WorkflowApplyResponse, WorkflowDeleteRequest, WorkflowDeleteResponse, WorkflowDetail,
    WorkflowListRequest, WorkflowListResponse, WorkflowPauseRequest, WorkflowResumeRequest,
    WorkflowSchemaRequest, WorkflowSchemaResponse, WorkflowShowRequest, WorkflowSummary,
};
