//! The dispatch of every command of the table to one backend (150, statements C1 to C5).

use pero_contracts::api::{
    ApiError, Backend, Caller, Command, CommandInfo, DaemonReloadRequest, DaemonStatusRequest,
    ErrorCode, RunCancelRequest, RunListRequest, RunLogRequest, RunRerunRequest, RunResumeRequest,
    RunShowRequest, RunStartRequest, SecretNamesRequest, SpaceVarsRequest, WorkflowApplyRequest,
    WorkflowCheckRequest, WorkflowDeleteRequest, WorkflowListRequest, WorkflowPauseRequest,
    WorkflowResumeRequest, WorkflowSchemaRequest, WorkflowSchemaResponse, WorkflowShowRequest,
    encode_error,
};

use super::{Dispatch, answer};

/// The dispatch of every command of `COMMANDS` to one backend.
///
/// It checks no identity and no level, keeps no state and calls nothing but the backend: the
/// backend authenticates and authorizes.
#[derive(Debug, Clone)]
pub struct Commands<B> {
    backend: B,
}

impl<B> Commands<B> {
    /// The dispatch to this backend.
    pub fn new(backend: B) -> Commands<B> {
        Commands { backend }
    }

    /// The backend given to `new`.
    pub fn backend(&self) -> &B {
        &self.backend
    }
}

/// One arm for each request type: the command with the name of the type is answered by
/// `answer` for that type.
macro_rules! arms {
    ($backend:expr, $command:expr, $caller:expr, $body:expr; $($request:ty),+ $(,)?) => {
        match $command.name {
            $(<$request as Command>::NAME => answer::<$request, B>($backend, $caller, $body).await,)+
            name => no_handler(name),
        }
    };
}

impl<B: Backend> Dispatch for Commands<B> {
    async fn dispatch(
        &self,
        command: &'static CommandInfo,
        caller: &Caller,
        body: &[u8],
    ) -> (u16, Vec<u8>) {
        arms!(
            &self.backend, command, caller, body;
            RunStartRequest,
            RunRerunRequest,
            RunResumeRequest,
            RunCancelRequest,
            RunListRequest,
            RunShowRequest,
            RunLogRequest,
            WorkflowListRequest,
            WorkflowShowRequest,
            WorkflowSchemaRequest,
            WorkflowCheckRequest,
            WorkflowApplyRequest,
            WorkflowDeleteRequest,
            WorkflowPauseRequest,
            WorkflowResumeRequest,
            DaemonStatusRequest,
            DaemonReloadRequest,
            SecretNamesRequest,
            SpaceVarsRequest,
        )
    }
}

/// The answer for a command of the table that has no arm here: a fault of the daemon, never
/// `unknown_command` (C3).
fn no_handler(name: &str) -> (u16, Vec<u8>) {
    let message = format!("the server has no handler for the command {name}");
    log::error!("{message}");
    encode_error(&ApiError::new(ErrorCode::Internal, message))
}

/// The answer of `workflow_schema`, the same for every caller (016, D36 and B21).
pub fn workflow_schema_response() -> WorkflowSchemaResponse {
    WorkflowSchemaResponse {
        schema: pero_contracts::workflow::workflow_schema(),
    }
}
