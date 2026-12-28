//! The interface between the API server and the engine side.

use super::access::Caller;
use super::check::WorkflowCheckRequest;
use super::command::Command;
use super::daemon::{
    DaemonReloadRequest, DaemonStatusRequest, SecretNamesRequest, SpaceVarsRequest,
};
use super::error::ApiError;
use super::log::RunLogRequest;
use super::requests::{
    RunCancelRequest, RunListRequest, RunRerunRequest, RunResumeRequest, RunShowRequest,
    RunStartRequest,
};
use super::workflow::{
    WorkflowApplyRequest, WorkflowDeleteRequest, WorkflowListRequest, WorkflowPauseRequest,
    WorkflowResumeRequest, WorkflowSchemaRequest, WorkflowShowRequest,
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

/// Carries out the eight workflow commands.
pub trait WorkflowBackend:
    Handle<WorkflowListRequest>
    + Handle<WorkflowShowRequest>
    + Handle<WorkflowSchemaRequest>
    + Handle<WorkflowCheckRequest>
    + Handle<WorkflowApplyRequest>
    + Handle<WorkflowDeleteRequest>
    + Handle<WorkflowPauseRequest>
    + Handle<WorkflowResumeRequest>
{
}

impl<T> WorkflowBackend for T where
    T: Handle<WorkflowListRequest>
        + Handle<WorkflowShowRequest>
        + Handle<WorkflowSchemaRequest>
        + Handle<WorkflowCheckRequest>
        + Handle<WorkflowApplyRequest>
        + Handle<WorkflowDeleteRequest>
        + Handle<WorkflowPauseRequest>
        + Handle<WorkflowResumeRequest>
{
}

/// Carries out the four daemon commands.
pub trait DaemonBackend:
    Handle<DaemonStatusRequest>
    + Handle<DaemonReloadRequest>
    + Handle<SecretNamesRequest>
    + Handle<SpaceVarsRequest>
{
}

impl<T> DaemonBackend for T where
    T: Handle<DaemonStatusRequest>
        + Handle<DaemonReloadRequest>
        + Handle<SecretNamesRequest>
        + Handle<SpaceVarsRequest>
{
}

/// Carries out every command of `COMMANDS`.
pub trait Backend: RunBackend + WorkflowBackend + DaemonBackend {}

impl<T> Backend for T where T: RunBackend + WorkflowBackend + DaemonBackend {}
