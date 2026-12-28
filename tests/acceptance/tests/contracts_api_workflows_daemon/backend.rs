//! Cases 109 to 112: the three backend traits and a whole request in memory (specification,
//! H4 to H6).

use std::cell::RefCell;
use std::rc::Rc;

use pero_contracts::api::{
    ApiError, Backend, Caller, CheckReport, Command, DaemonBackend, DaemonReloadRequest,
    DaemonReloadResponse, DaemonStatus, DaemonStatusRequest, ErrorCode, Handle, ResponseError,
    RunCancelRequest, RunDetail, RunListRequest, RunListResponse, RunLogRequest, RunLogResponse,
    RunRerunRequest, RunResponse, RunResumeRequest, RunShowRequest, RunStartRequest,
    SecretNamesRequest, SecretNamesResponse, SpaceVarsRequest, SpaceVarsResponse,
    WorkflowApplyRequest, WorkflowApplyResponse, WorkflowBackend, WorkflowCheckRequest,
    WorkflowDeleteRequest, WorkflowDeleteResponse, WorkflowDetail, WorkflowListRequest,
    WorkflowListResponse, WorkflowPauseRequest, WorkflowResumeRequest, WorkflowSchemaRequest,
    WorkflowSchemaResponse, WorkflowShowRequest, WorkflowSummary, daemon_version, decode_response,
};
use pero_contracts::workflow::workflow_schema;

use crate::examples::{EX19_3, EX19_REFUSALS, EX22_2, EX24, EX26, YML};
use crate::support::{aw, block_on, ex22_empty, ex24_secrets, ex24_vars, pp, read, serve, wf};

/// The message of the answer of `Stub2` to `workflow_delete`.
const FOLDER_MANAGED: &str =
    "the space team is managed through its folder: its workflows are changed there";

/// The error of a command that the test backend does not carry out.
fn not_built() -> ApiError {
    ApiError::new(ErrorCode::Unavailable, "not built")
}

/// `Stub2` of the test cases: a backend for the nineteen commands that keeps the names of
/// the commands it was called with.
struct Stub2 {
    calls: Rc<RefCell<Vec<&'static str>>>,
}

impl Stub2 {
    fn new() -> Stub2 {
        Stub2 {
            calls: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn record(&self, name: &'static str) {
        self.calls.borrow_mut().push(name);
    }

    fn calls(&self) -> Vec<&'static str> {
        self.calls.borrow().clone()
    }
}

impl Handle<RunStartRequest> for Stub2 {
    async fn handle(&self, _: &Caller, _: RunStartRequest) -> Result<RunResponse, ApiError> {
        self.record(RunStartRequest::NAME);
        Err(not_built())
    }
}

impl Handle<RunRerunRequest> for Stub2 {
    async fn handle(&self, _: &Caller, _: RunRerunRequest) -> Result<RunResponse, ApiError> {
        self.record(RunRerunRequest::NAME);
        Err(not_built())
    }
}

impl Handle<RunResumeRequest> for Stub2 {
    async fn handle(&self, _: &Caller, _: RunResumeRequest) -> Result<RunResponse, ApiError> {
        self.record(RunResumeRequest::NAME);
        Err(not_built())
    }
}

impl Handle<RunCancelRequest> for Stub2 {
    async fn handle(&self, _: &Caller, _: RunCancelRequest) -> Result<RunResponse, ApiError> {
        self.record(RunCancelRequest::NAME);
        Err(not_built())
    }
}

impl Handle<RunListRequest> for Stub2 {
    async fn handle(&self, _: &Caller, _: RunListRequest) -> Result<RunListResponse, ApiError> {
        self.record(RunListRequest::NAME);
        Ok(RunListResponse {
            runs: vec![],
            next: None,
        })
    }
}

impl Handle<RunShowRequest> for Stub2 {
    async fn handle(&self, _: &Caller, _: RunShowRequest) -> Result<RunDetail, ApiError> {
        self.record(RunShowRequest::NAME);
        Err(not_built())
    }
}

impl Handle<RunLogRequest> for Stub2 {
    async fn handle(&self, _: &Caller, _: RunLogRequest) -> Result<RunLogResponse, ApiError> {
        self.record(RunLogRequest::NAME);
        Err(not_built())
    }
}

impl Handle<WorkflowListRequest> for Stub2 {
    async fn handle(
        &self,
        _: &Caller,
        _: WorkflowListRequest,
    ) -> Result<WorkflowListResponse, ApiError> {
        self.record(WorkflowListRequest::NAME);
        Ok(WorkflowListResponse::new(vec![]))
    }
}

impl Handle<WorkflowShowRequest> for Stub2 {
    async fn handle(&self, _: &Caller, _: WorkflowShowRequest) -> Result<WorkflowDetail, ApiError> {
        self.record(WorkflowShowRequest::NAME);
        Ok(WorkflowDetail::new(&aw(), &wf(), YML, None, true))
    }
}

impl Handle<WorkflowSchemaRequest> for Stub2 {
    async fn handle(
        &self,
        _: &Caller,
        _: WorkflowSchemaRequest,
    ) -> Result<WorkflowSchemaResponse, ApiError> {
        self.record(WorkflowSchemaRequest::NAME);
        Ok(WorkflowSchemaResponse {
            schema: workflow_schema(),
        })
    }
}

impl Handle<WorkflowCheckRequest> for Stub2 {
    async fn handle(&self, _: &Caller, _: WorkflowCheckRequest) -> Result<CheckReport, ApiError> {
        self.record(WorkflowCheckRequest::NAME);
        Ok(read::<CheckReport>(EX19_3))
    }
}

impl Handle<WorkflowApplyRequest> for Stub2 {
    async fn handle(
        &self,
        _: &Caller,
        _: WorkflowApplyRequest,
    ) -> Result<WorkflowApplyResponse, ApiError> {
        self.record(WorkflowApplyRequest::NAME);
        match read::<CheckReport>(EX19_3).refusal() {
            Some(error) => Err(error),
            None => panic!("the third report of Ex19 has a finding and no refusal"),
        }
    }
}

impl Handle<WorkflowDeleteRequest> for Stub2 {
    async fn handle(
        &self,
        _: &Caller,
        _: WorkflowDeleteRequest,
    ) -> Result<WorkflowDeleteResponse, ApiError> {
        self.record(WorkflowDeleteRequest::NAME);
        Err(ApiError::new(ErrorCode::Conflict, FOLDER_MANAGED))
    }
}

impl Handle<WorkflowPauseRequest> for Stub2 {
    async fn handle(
        &self,
        _: &Caller,
        _: WorkflowPauseRequest,
    ) -> Result<WorkflowSummary, ApiError> {
        self.record(WorkflowPauseRequest::NAME);
        Ok(WorkflowSummary::new(&aw(), &wf(), Some(&pp()), true))
    }
}

impl Handle<WorkflowResumeRequest> for Stub2 {
    async fn handle(
        &self,
        _: &Caller,
        _: WorkflowResumeRequest,
    ) -> Result<WorkflowSummary, ApiError> {
        self.record(WorkflowResumeRequest::NAME);
        Ok(WorkflowSummary::new(&aw(), &wf(), None, true))
    }
}

impl Handle<DaemonStatusRequest> for Stub2 {
    async fn handle(&self, _: &Caller, _: DaemonStatusRequest) -> Result<DaemonStatus, ApiError> {
        self.record(DaemonStatusRequest::NAME);
        Ok(ex22_empty())
    }
}

impl Handle<DaemonReloadRequest> for Stub2 {
    async fn handle(
        &self,
        _: &Caller,
        _: DaemonReloadRequest,
    ) -> Result<DaemonReloadResponse, ApiError> {
        self.record(DaemonReloadRequest::NAME);
        Ok(DaemonReloadResponse::new(vec![]))
    }
}

impl Handle<SecretNamesRequest> for Stub2 {
    async fn handle(
        &self,
        _: &Caller,
        _: SecretNamesRequest,
    ) -> Result<SecretNamesResponse, ApiError> {
        self.record(SecretNamesRequest::NAME);
        Ok(ex24_secrets())
    }
}

impl Handle<SpaceVarsRequest> for Stub2 {
    async fn handle(&self, _: &Caller, _: SpaceVarsRequest) -> Result<SpaceVarsResponse, ApiError> {
        self.record(SpaceVarsRequest::NAME);
        Ok(ex24_vars())
    }
}

/// `OnlyWorkflows` of the test cases: a backend for the eight workflow commands and for
/// nothing else.
struct OnlyWorkflows;

/// `OnlyDaemon` of the test cases: a backend for the four daemon commands and for nothing
/// else.
struct OnlyDaemon;

/// Implements `Handle` of each command for a backend that carries out none of them.
macro_rules! carries_out_nothing {
    ($backend:ty: $($request:ty),+ $(,)?) => {
        $(
            impl Handle<$request> for $backend {
                async fn handle(
                    &self,
                    _: &Caller,
                    _: $request,
                ) -> Result<<$request as Command>::Response, ApiError> {
                    Err(not_built())
                }
            }
        )+
    };
}

carries_out_nothing!(OnlyWorkflows:
    WorkflowListRequest,
    WorkflowShowRequest,
    WorkflowSchemaRequest,
    WorkflowCheckRequest,
    WorkflowApplyRequest,
    WorkflowDeleteRequest,
    WorkflowPauseRequest,
    WorkflowResumeRequest,
);

carries_out_nothing!(OnlyDaemon:
    DaemonStatusRequest,
    DaemonReloadRequest,
    SecretNamesRequest,
    SpaceVarsRequest,
);

/// Compiles only for a backend of the workflow group. Calls one of its commands.
fn as_workflow_backend<B: WorkflowBackend>(
    backend: &B,
    caller: &Caller,
) -> Result<WorkflowListResponse, ApiError> {
    block_on(backend.handle(caller, WorkflowListRequest::default()))
}

/// Compiles only for a backend of the daemon group. Calls one of its commands.
fn as_daemon_backend<B: DaemonBackend>(
    backend: &B,
    caller: &Caller,
) -> Result<DaemonReloadResponse, ApiError> {
    block_on(backend.handle(caller, DaemonReloadRequest::default()))
}

/// What `as_backend` collects.
struct Answers {
    status: Result<DaemonStatus, ApiError>,
    list: Result<WorkflowListResponse, ApiError>,
    runs: Result<RunListResponse, ApiError>,
}

/// Compiles only for a backend of every command. No call names the command or the type of
/// the answer: the type of the request selects the implementation.
async fn as_backend<B: Backend>(backend: &B, caller: &Caller) -> Answers {
    let status = backend.handle(caller, DaemonStatusRequest {}).await;
    let list = backend.handle(caller, WorkflowListRequest::default()).await;
    let runs = backend.handle(caller, RunListRequest::default()).await;
    Answers { status, list, runs }
}

#[test]
fn case_109_a_type_that_handles_the_nineteen_commands_is_a_backend_of_each_group() {
    // There is no `impl` of `WorkflowBackend`, `DaemonBackend` or `Backend` in the tests.
    let stub = Stub2::new();
    let caller = Caller::Local { uid: 501 };

    assert_eq!(
        as_workflow_backend(&stub, &caller),
        Ok(WorkflowListResponse { workflows: vec![] })
    );
    assert_eq!(
        as_daemon_backend(&stub, &caller),
        Ok(DaemonReloadResponse { files: vec![] })
    );
    assert_eq!(stub.calls(), ["workflow_list", "daemon_reload"]);

    let stub = Stub2::new();
    let answers = block_on(as_backend(&stub, &caller));

    match answers.status {
        Ok(status) => {
            assert_eq!(status.steps.limit, 8);
            assert_eq!(status, ex22_empty());
        }
        Err(error) => panic!("daemon_status failed: {error:?}"),
    }
    match answers.list {
        Ok(list) => assert!(list.workflows.is_empty()),
        Err(error) => panic!("workflow_list failed: {error:?}"),
    }
    match answers.runs {
        Ok(runs) => {
            assert!(runs.runs.is_empty());
            assert_eq!(runs.next, None);
        }
        Err(error) => panic!("run_list failed: {error:?}"),
    }
    assert_eq!(stub.calls(), ["daemon_status", "workflow_list", "run_list"]);
}

/// Implemented once for every type, and a second time, with another marker, for a type that
/// is `Send`. So `<T as NotSend<_>>::holds()` compiles only for a type that is not `Send`:
/// for any other type the marker is ambiguous.
trait NotSend<Marker> {
    fn holds() {}
}

impl<T: ?Sized> NotSend<()> for T {}

impl<T: ?Sized + Send> NotSend<u8> for T {}

/// The same for `Sync`.
trait NotSync<Marker> {
    fn holds() {}
}

impl<T: ?Sized> NotSync<()> for T {}

impl<T: ?Sized + Sync> NotSync<u8> for T {}

#[test]
fn case_110_a_backend_of_one_group_is_that_group_and_need_not_be_send_or_sync() {
    let caller = Caller::Local { uid: 501 };

    // A backend of one group, without the run commands and without the other group.
    let error = match as_workflow_backend(&OnlyWorkflows, &caller) {
        Err(error) => error,
        Ok(answer) => panic!("expected an error, got {answer:?}"),
    };
    assert_eq!(error, not_built());
    let error = match as_daemon_backend(&OnlyDaemon, &caller) {
        Err(error) => error,
        Ok(answer) => panic!("expected an error, got {answer:?}"),
    };
    assert_eq!(error.code, ErrorCode::Unavailable);
    assert_eq!(error.message, "not built");

    // The stub holds an `Rc<RefCell<…>>`: these two lines compile only because it is
    // neither `Send` nor `Sync`, and case 109 compiles with it.
    <Stub2 as NotSend<_>>::holds();
    <Stub2 as NotSync<_>>::holds();

    let stub = Stub2::new();
    let shared = Rc::clone(&stub.calls);
    let answers = block_on(as_backend(&stub, &caller));
    assert!(answers.status.is_ok());
    assert!(answers.list.is_ok());
    assert!(answers.runs.is_ok());
    assert_eq!(
        *shared.borrow(),
        ["daemon_status", "workflow_list", "run_list"]
    );
    assert_eq!(Rc::strong_count(&shared), 2);
}

/// The text of a body.
fn text(body: &[u8]) -> &str {
    match std::str::from_utf8(body) {
        Ok(text) => text,
        Err(error) => panic!("the body is not UTF-8: {error}"),
    }
}

#[test]
fn case_111_a_request_of_each_group_is_read_handled_and_answered() {
    let stub = Stub2::new();
    let caller = Caller::Local { uid: 501 };

    // An empty body is a request of `workflow_schema`.
    let (status, body) = block_on(serve::<_, WorkflowSchemaRequest>(&stub, &caller, b""));
    assert_eq!(status, 200);
    match decode_response::<WorkflowSchemaRequest>(status, &body) {
        Ok(answer) => assert_eq!(answer.schema, workflow_schema()),
        Err(error) => panic!("the answer of workflow_schema was not read: {error:?}"),
    }

    let (status, body) = block_on(serve::<_, DaemonStatusRequest>(&stub, &caller, b"{}"));
    assert_eq!(status, 200);
    assert_eq!(text(&body), EX22_2);
    assert_eq!(daemon_version(&body), Some("0.1.0".to_string()));

    // The backend refuses the file with `refusal()` of the third report of `Ex19`.
    let (status, body) = block_on(serve::<_, WorkflowApplyRequest>(
        &stub,
        &caller,
        br#"{"space":"sandbox","yaml":"x"}"#,
    ));
    assert_eq!(status, 422);
    assert_eq!(text(&body), EX26);
    match decode_response::<WorkflowApplyRequest>(status, &body) {
        Err(ResponseError::Api(error)) => {
            assert_eq!(error.code, ErrorCode::Invalid);
            assert_eq!(error.message, EX19_REFUSALS[1]);
        }
        other => panic!("expected ResponseError::Api, got {other:?}"),
    }

    // A `source_root` that is not absolute: the backend is not called.
    let (status, body) = block_on(serve::<_, WorkflowApplyRequest>(
        &stub,
        &caller,
        br#"{"space":"sandbox","yaml":"x","source_root":"rel"}"#,
    ));
    assert_eq!(status, 400);
    match decode_response::<WorkflowApplyRequest>(status, &body) {
        Err(ResponseError::Api(error)) => assert_eq!(error.code, ErrorCode::BadRequest),
        other => panic!("expected ResponseError::Api, got {other:?}"),
    }

    let (status, body) = block_on(serve::<_, WorkflowDeleteRequest>(
        &stub,
        &caller,
        br#"{"space":"team","workflow":"w"}"#,
    ));
    assert_eq!(status, 409);
    match decode_response::<WorkflowDeleteRequest>(status, &body) {
        Err(ResponseError::Api(error)) => {
            assert_eq!(error.code, ErrorCode::Conflict);
            assert_eq!(error.message, FOLDER_MANAGED);
        }
        other => panic!("expected ResponseError::Api, got {other:?}"),
    }

    let (status, body) = block_on(serve::<_, WorkflowPauseRequest>(
        &stub,
        &caller,
        br#"{"space":"team","workflow":"portal-export"}"#,
    ));
    assert_eq!(status, 200);
    match decode_response::<WorkflowPauseRequest>(status, &body) {
        Ok(summary) => {
            assert!(summary.schedule.paused);
            assert_eq!(
                summary,
                WorkflowSummary::new(&aw(), &wf(), Some(&pp()), true)
            );
        }
        Err(error) => panic!("the answer of workflow_pause was not read: {error:?}"),
    }

    let (status, body) = block_on(serve::<_, SecretNamesRequest>(
        &stub,
        &caller,
        br#"{"space":"team"}"#,
    ));
    assert_eq!(status, 200);
    assert_eq!(text(&body), EX24[0]);

    // The stub was not called for the second apply.
    assert_eq!(
        stub.calls(),
        [
            "workflow_schema",
            "daemon_status",
            "workflow_apply",
            "workflow_delete",
            "workflow_pause",
            "secret_names",
        ]
    );
}

#[test]
fn case_112_the_answer_of_one_command_does_not_read_as_the_answer_of_another() {
    let stub = Stub2::new();
    let caller = Caller::Local { uid: 501 };

    let (status, body) = block_on(serve::<_, WorkflowListRequest>(&stub, &caller, b""));
    assert_eq!(status, 200);
    assert_eq!(body, br#"{"workflows":[]}"#);

    match decode_response::<DaemonReloadRequest>(status, &body) {
        Err(ResponseError::Malformed {
            command, status, ..
        }) => {
            assert_eq!(command, "daemon_reload");
            assert_eq!(status, 200);
        }
        other => panic!("expected ResponseError::Malformed, got {other:?}"),
    }

    match decode_response::<WorkflowListRequest>(status, &body) {
        Ok(answer) => assert!(answer.workflows.is_empty()),
        Err(error) => panic!("the answer of workflow_list was not read: {error:?}"),
    }
    assert_eq!(stub.calls(), ["workflow_list"]);
}
