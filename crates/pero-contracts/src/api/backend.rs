//! The interface between the API server and the engine side.

use super::access::Caller;
use super::command::Command;
use super::error::ApiError;
use super::log::RunLogRequest;
use super::requests::{
    RunCancelRequest, RunListRequest, RunRerunRequest, RunResumeRequest, RunShowRequest,
    RunStartRequest,
};

/// Carries out the command `C` for a caller. The engine side implements it for every command
/// it serves; the server calls it with a request that `decode_request` returned.
pub trait Handle<C: Command> {
    /// Carries out the request for the caller and gives the answer of the command, or why
    /// the command failed.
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
