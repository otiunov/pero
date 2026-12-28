//! Cases 40 to 43: the interface between the API server and the engine side (specification,
//! H1 to H3, and P3 to P5, N2 and N5 through a whole request in memory).

use std::cell::{Cell, RefCell};
use std::fmt::Debug;
use std::rc::Rc;

use pero_contracts::api::{
    ApiError, Caller, Command, ErrorBody, ErrorCode, Handle, ResponseError, RunBackend,
    RunCancelRequest, RunDetail, RunListRequest, RunListResponse, RunLogRequest, RunLogResponse,
    RunRerunRequest, RunResponse, RunResumeRequest, RunShowRequest, RunStartRequest,
    decode_response, encode_error, route,
};

use crate::support::{
    EX6, EX9_PLAIN, Probe, ProbeAnswer, RUN_COMMANDS, block_on, detail, ex4, ex5, ex6_cancel,
    ex6_resume, ex6_show, ex8_empty, ex9_plain, read, serve, summary,
};

/// `Stub` of the test cases: a backend for the seven run commands that keeps the names of
/// the commands it was called with.
struct Stub {
    calls: Rc<RefCell<Vec<String>>>,
}

impl Stub {
    fn new() -> Stub {
        Stub {
            calls: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn record(&self, name: &str) {
        self.calls.borrow_mut().push(name.to_string());
    }

    fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl Handle<RunStartRequest> for Stub {
    async fn handle(
        &self,
        _caller: &Caller,
        _request: RunStartRequest,
    ) -> Result<RunResponse, ApiError> {
        self.record(RunStartRequest::NAME);
        Ok(RunResponse { run: summary() })
    }
}

impl Handle<RunRerunRequest> for Stub {
    async fn handle(
        &self,
        _caller: &Caller,
        _request: RunRerunRequest,
    ) -> Result<RunResponse, ApiError> {
        self.record(RunRerunRequest::NAME);
        Ok(RunResponse { run: summary() })
    }
}

impl Handle<RunResumeRequest> for Stub {
    async fn handle(
        &self,
        _caller: &Caller,
        _request: RunResumeRequest,
    ) -> Result<RunResponse, ApiError> {
        self.record(RunResumeRequest::NAME);
        Ok(RunResponse { run: summary() })
    }
}

impl Handle<RunCancelRequest> for Stub {
    async fn handle(
        &self,
        _caller: &Caller,
        _request: RunCancelRequest,
    ) -> Result<RunResponse, ApiError> {
        self.record(RunCancelRequest::NAME);
        Ok(RunResponse { run: summary() })
    }
}

impl Handle<RunListRequest> for Stub {
    async fn handle(
        &self,
        _caller: &Caller,
        _request: RunListRequest,
    ) -> Result<RunListResponse, ApiError> {
        self.record(RunListRequest::NAME);
        Ok(ex8_empty())
    }
}

impl Handle<RunShowRequest> for Stub {
    async fn handle(
        &self,
        _caller: &Caller,
        _request: RunShowRequest,
    ) -> Result<RunDetail, ApiError> {
        self.record(RunShowRequest::NAME);
        Ok(detail())
    }
}

impl Handle<RunLogRequest> for Stub {
    async fn handle(
        &self,
        _caller: &Caller,
        _request: RunLogRequest,
    ) -> Result<RunLogResponse, ApiError> {
        self.record(RunLogRequest::NAME);
        Err(ApiError::new(ErrorCode::NotFound, "no log"))
    }
}

/// What `all` collects: the result of each of the seven commands.
struct Answers {
    start: Result<RunResponse, ApiError>,
    rerun: Result<RunResponse, ApiError>,
    resume: Result<RunResponse, ApiError>,
    cancel: Result<RunResponse, ApiError>,
    list: Result<RunListResponse, ApiError>,
    show: Result<RunDetail, ApiError>,
    log: Result<RunLogResponse, ApiError>,
}

/// `all` of the test cases: calls `handle` once with each of the seven request types. No
/// call names the command: the type of the request selects the implementation.
async fn all<B: RunBackend>(backend: &B, caller: &Caller) -> Answers {
    let start = backend.handle(caller, ex4()).await;
    let rerun = backend.handle(caller, ex5()).await;
    let resume = backend.handle(caller, ex6_resume()).await;
    let cancel = backend.handle(caller, ex6_cancel()).await;
    let list = backend.handle(caller, RunListRequest::default()).await;
    let show = backend.handle(caller, ex6_show()).await;
    let log = backend.handle(caller, ex9_plain()).await;
    Answers {
        start,
        rerun,
        resume,
        cancel,
        list,
        show,
        log,
    }
}

/// The answers are those of the `Stub`.
fn are_those_of_the_stub(answers: Answers) {
    let run = RunResponse { run: summary() };
    assert_eq!(answers.start, Ok(run.clone()));
    assert_eq!(answers.rerun, Ok(run.clone()));
    assert_eq!(answers.resume, Ok(run.clone()));
    assert_eq!(answers.cancel, Ok(run));

    let list = answers.list.unwrap();
    assert!(list.runs.is_empty());
    assert_eq!(list.next, None);
    assert_eq!(list, ex8_empty());

    assert_eq!(answers.show, Ok(detail()));

    match answers.log {
        Err(error) => {
            assert_eq!(error.code, ErrorCode::NotFound);
            assert_eq!(error.message, "no log");
        }
        Ok(answer) => panic!("expected an error, got {answer:?}"),
    }
}

#[test]
fn case_40_a_type_that_handles_the_seven_run_commands_is_a_run_backend() {
    // There is no `impl RunBackend for Stub`.
    let stub = Stub::new();
    let caller = Caller::Local { uid: 501 };

    let answers = block_on(all(&stub, &caller));

    are_those_of_the_stub(answers);
    assert_eq!(stub.calls(), RUN_COMMANDS);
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
fn case_41_a_backend_need_not_be_send_or_sync() {
    // The stub holds an `Rc<RefCell<…>>`: these two lines compile only because it is
    // neither `Send` nor `Sync`.
    <Stub as NotSend<_>>::holds();
    <Stub as NotSync<_>>::holds();

    let stub = Stub::new();
    let shared = Rc::clone(&stub.calls);
    let caller = Caller::Local { uid: 501 };

    let answers = block_on(all(&stub, &caller));

    are_those_of_the_stub(answers);
    assert_eq!(*shared.borrow(), RUN_COMMANDS);
    assert_eq!(Rc::strong_count(&shared), 2);
}

/// A backend for one command, defined outside the crate: it counts its calls.
struct ProbeOnly {
    calls: Cell<u32>,
}

impl Handle<Probe> for ProbeOnly {
    async fn handle(&self, _caller: &Caller, _request: Probe) -> Result<ProbeAnswer, ApiError> {
        self.calls.set(self.calls.get() + 1);
        Ok(ProbeAnswer { fail: false })
    }
}

#[test]
fn case_42_a_backend_for_one_command_is_served_without_the_others() {
    let backend = ProbeOnly {
        calls: Cell::new(0),
    };
    let caller = Caller::Local { uid: 501 };

    let (status, body) = block_on(serve::<_, Probe>(&backend, &caller, br#"{"n":8}"#));
    assert_eq!(status, 200);
    assert_eq!(body, br#"{"fail":false}"#);
    assert_eq!(backend.calls.get(), 1);

    // The error of `validate`: the backend is not called.
    let (status, body) = block_on(serve::<_, Probe>(&backend, &caller, br#"{"n":7}"#));
    assert_eq!(status, 400);
    let (_, expected) = encode_error(&ApiError::new(ErrorCode::BadRequest, "seven"));
    assert_eq!(body, expected);
    assert_eq!(backend.calls.get(), 1);

    // A body that is not an object: the backend is not called.
    let (status, body) = block_on(serve::<_, Probe>(&backend, &caller, b"[]"));
    assert_eq!(status, 400);
    let read_back: ErrorBody = read(std::str::from_utf8(&body).unwrap());
    assert_eq!(read_back.error.code, ErrorCode::BadRequest);
    assert!(std::str::from_utf8(&body).unwrap().contains("bad_request"));
    assert_eq!(backend.calls.get(), 1);
}

/// `dispatch` of the test cases: one whole request in memory.
async fn dispatch<B: RunBackend>(
    backend: &B,
    caller: &Caller,
    method: &str,
    target: &str,
    body: &[u8],
) -> (u16, Vec<u8>) {
    let info = match route(method, target) {
        Ok(info) => info,
        Err(error) => return encode_error(&error),
    };
    match info.name {
        "run_start" => serve::<B, RunStartRequest>(backend, caller, body).await,
        "run_rerun" => serve::<B, RunRerunRequest>(backend, caller, body).await,
        "run_resume" => serve::<B, RunResumeRequest>(backend, caller, body).await,
        "run_cancel" => serve::<B, RunCancelRequest>(backend, caller, body).await,
        "run_list" => serve::<B, RunListRequest>(backend, caller, body).await,
        "run_show" => serve::<B, RunShowRequest>(backend, caller, body).await,
        "run_log" => serve::<B, RunLogRequest>(backend, caller, body).await,
        other => panic!("the test serves no command {other}"),
    }
}

/// The answer is an error of the daemon. Returns it.
fn api_error<C: Command>(status: u16, body: &[u8]) -> ApiError
where
    C::Response: Debug,
{
    match decode_response::<C>(status, body) {
        Err(ResponseError::Api(error)) => error,
        other => panic!("expected ResponseError::Api, got {other:?}"),
    }
}

#[test]
fn case_43_a_whole_request_is_routed_read_handled_and_answered() {
    let stub = Stub::new();
    let caller = Caller::Local { uid: 501 };
    let ask = |method: &str, target: &str, body: &[u8]| {
        block_on(dispatch(&stub, &caller, method, target, body))
    };

    let (status, body) = ask("POST", "/v1/run_show", EX6.as_bytes());
    assert_eq!(status, 200);
    match decode_response::<RunShowRequest>(status, &body) {
        Ok(answer) => assert_eq!(answer, detail()),
        Err(error) => panic!("the answer of run_show was not read: {error:?}"),
    }

    let (status, body) = ask("GET", "/v1/run_show", EX6.as_bytes());
    assert_eq!(status, 405);
    let error = api_error::<RunShowRequest>(status, &body);
    assert_eq!(error.code, ErrorCode::MethodNotAllowed);

    let (status, body) = ask("POST", "/v1/nope", EX6.as_bytes());
    assert_eq!(status, 404);
    let error = api_error::<RunShowRequest>(status, &body);
    assert_eq!(error.code, ErrorCode::UnknownCommand);

    let (status, body) = ask("POST", "/v1/run_log", EX9_PLAIN.as_bytes());
    assert_eq!(status, 404);
    let error = api_error::<RunLogRequest>(status, &body);
    assert_eq!(error.code, ErrorCode::NotFound);
    assert_eq!(error.message, "no log");

    let (status, body) = ask("POST", "/v1/run_list", b"");
    assert_eq!(status, 200);
    match decode_response::<RunListRequest>(status, &body) {
        Ok(answer) => {
            assert!(answer.runs.is_empty());
            assert_eq!(answer.next, None);
        }
        Err(error) => panic!("the answer of run_list was not read: {error:?}"),
    }

    // The two requests that `route` refused did not reach the backend.
    assert_eq!(stub.calls(), ["run_show", "run_log", "run_list"]);
}
