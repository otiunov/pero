//! Unit tests of the server, the client and the command `pero run`: cases 50 to 60 and 83 of
//! 020-skeleton.
//!
//! No test waits for time: each waits for a future of its own process. No request body has
//! more than `MAX_REQUEST_BYTES + 1` bytes.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::future::poll_fn;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::rc::Rc;
use std::task::{Poll, Waker};

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::client::conn::http1::SendRequest;
use hyper::header::HeaderMap;
use hyper::{Method, Request};
use hyper_util::rt::TokioIo;
use pero_contracts::api::{
    ApiError, COMMANDS, Caller, CommandInfo, ErrorBody, ErrorCode, Handle, MAX_REQUEST_BYTES,
    ResponseError, RunResponse, RunStartRequest, RunSummary, decode_request, encode_error,
    encode_response, route,
};
use pero_contracts::state::{Actor, RunContext, RunState, RunStatus, StateFile, Trigger};
use pero_contracts::{ContentHash, Interval, RunId, SpaceName, Timestamp, WorkflowName};
use tokio::net::{UnixListener, UnixStream};
use tokio::task::JoinHandle;

use crate::cli::{CliError, RunArgs, run};
use crate::client::{Client, ClientError};
use crate::server::{BindError, Dispatch, Listener, ServeError, answer, serve};

/// A future that completes once it is opened; it stands for a release and for a shutdown.
#[derive(Default)]
struct Gate {
    open: Cell<bool>,
    wakers: RefCell<Vec<Waker>>,
}

impl Gate {
    fn open(&self) {
        self.open.set(true);
        for waker in self.wakers.borrow_mut().drain(..) {
            waker.wake();
        }
    }

    async fn opened(&self) {
        poll_fn(|context| {
            if self.open.get() {
                Poll::Ready(())
            } else {
                self.wakers.borrow_mut().push(context.waker().clone());
                Poll::Pending
            }
        })
        .await;
    }
}

/// A `Dispatch` that records its calls and returns a fixed answer. A request with the body
/// `wait` is answered only after the release.
struct Recording {
    status: u16,
    body: Vec<u8>,
    calls: RefCell<Vec<(&'static str, Caller, Vec<u8>)>>,
    release: Gate,
}

impl Recording {
    fn new(status: u16, body: &[u8]) -> Rc<Recording> {
        Rc::new(Recording {
            status,
            body: body.to_vec(),
            calls: RefCell::new(Vec::new()),
            release: Gate::default(),
        })
    }
}

impl Dispatch for Recording {
    async fn dispatch(
        &self,
        command: &'static CommandInfo,
        caller: &Caller,
        body: &[u8],
    ) -> (u16, Vec<u8>) {
        self.calls
            .borrow_mut()
            .push((command.name, caller.clone(), body.to_vec()));
        if body == b"wait" {
            self.release.opened().await;
        }
        (self.status, self.body.clone())
    }
}

/// A running `serve` on a socket in a temporary folder.
struct Served {
    temp: tempfile::TempDir,
    socket: PathBuf,
    shutdown: Rc<Gate>,
    task: JoinHandle<Result<(), ServeError>>,
}

fn start<D: Dispatch + 'static>(dispatch: Rc<D>) -> Served {
    let temp = tempfile::tempdir().unwrap();
    let socket = temp.path().join("s.sock");
    let listener = Listener::bind(&socket).unwrap();
    assert_eq!(listener.socket(), socket);
    let shutdown = Rc::new(Gate::default());
    let gate = Rc::clone(&shutdown);
    let task =
        tokio::task::spawn_local(async move { serve(listener, dispatch, gate.opened()).await });
    Served {
        temp,
        socket,
        shutdown,
        task,
    }
}

impl Served {
    fn client(&self) -> Client {
        Client::new(&self.socket)
    }

    async fn connect(&self) -> Conn {
        Conn::open(&self.socket).await
    }
}

/// One connection of an HTTP/1 client that stays open, with the whole answer to look at.
struct Conn {
    sender: SendRequest<Full<Bytes>>,
}

struct Answer {
    status: u16,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Answer {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(|value| value.to_str().unwrap())
    }
}

impl Conn {
    async fn open(socket: &std::path::Path) -> Conn {
        let stream = UnixStream::connect(socket).await.unwrap();
        let (sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
            .await
            .unwrap();
        tokio::task::spawn_local(async move {
            let _ = connection.await;
        });
        Conn { sender }
    }

    async fn request(&mut self, method: Method, target: &str, body: &[u8]) -> Answer {
        let request = Request::builder()
            .method(method)
            .uri(target)
            .header("host", "pero")
            .body(Full::new(Bytes::copy_from_slice(body)))
            .unwrap();
        self.sender.ready().await.unwrap();
        let response = self.sender.send_request(request).await.unwrap();
        let status = response.status().as_u16();
        let headers = response.headers().clone();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        Answer {
            status,
            headers,
            body: body.to_vec(),
        }
    }
}

fn error_of(body: &[u8]) -> ApiError {
    serde_json::from_slice::<ErrorBody>(body).unwrap().error
}

fn t0() -> Timestamp {
    "2026-12-25T03:00:00.000Z".parse().unwrap()
}

fn space() -> SpaceName {
    SpaceName::new("demo").unwrap()
}

fn workflow() -> WorkflowName {
    WorkflowName::new("hello").unwrap()
}

fn run_response() -> RunResponse {
    let run_id = RunId::new(t0(), 7);
    let state = RunState {
        format: RunState::FORMAT,
        run_id: run_id.clone(),
        space: space(),
        workflow: workflow(),
        status: RunStatus::Queued,
        started_at: t0(),
        ended_at: None,
        requests: Vec::new(),
    };
    let context = RunContext {
        format: RunContext::FORMAT,
        run_id,
        space: space(),
        workflow: workflow(),
        workflow_version: 1,
        workflow_hash: ContentHash::of(b"hello"),
        trigger: Trigger::Manual,
        started_by: Actor::User {
            name: "alice".to_owned(),
        },
        started_at: t0(),
        interval: Interval::new(t0(), t0()).unwrap(),
        run_attempt: 1,
        params: BTreeMap::new(),
        overridden: BTreeSet::new(),
        vars: BTreeMap::new(),
    };
    RunResponse {
        run: RunSummary::new(&state, &context),
    }
}

fn request() -> RunStartRequest {
    RunStartRequest {
        space: space(),
        workflow: workflow(),
        params: BTreeMap::new(),
    }
}

/// A backend that counts its calls and returns a fixed result.
struct Fixed {
    result: Result<RunResponse, ApiError>,
    calls: RefCell<Vec<(Caller, RunStartRequest)>>,
}

impl Fixed {
    fn new(result: Result<RunResponse, ApiError>) -> Rc<Fixed> {
        Rc::new(Fixed {
            result,
            calls: RefCell::new(Vec::new()),
        })
    }
}

impl Handle<RunStartRequest> for Fixed {
    async fn handle(
        &self,
        caller: &Caller,
        request: RunStartRequest,
    ) -> Result<RunResponse, ApiError> {
        self.calls.borrow_mut().push((caller.clone(), request));
        self.result.clone()
    }
}

impl Dispatch for Fixed {
    async fn dispatch(
        &self,
        _command: &'static CommandInfo,
        caller: &Caller,
        body: &[u8],
    ) -> (u16, Vec<u8>) {
        answer::<RunStartRequest, _>(self, caller, body).await
    }
}

fn conflict() -> ApiError {
    ApiError::new(ErrorCode::Conflict, "the workflow hello is paused")
}

/// Case 50 (T1).
#[tokio::test(flavor = "local")]
async fn bind_creates_a_socket_for_the_user_alone_and_refuses_a_path_that_exists() {
    let temp = tempfile::tempdir().unwrap();

    let free = temp.path().join("free.sock");
    let listener = Listener::bind(&free).unwrap();
    assert_eq!(listener.socket(), free);
    let mode = std::fs::metadata(&free).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);

    let file = temp.path().join("file");
    std::fs::write(&file, b"keep").unwrap();
    match Listener::bind(&file).unwrap_err() {
        BindError::Bind { socket, .. } => assert_eq!(socket, file),
        other => panic!("expected Bind, found {other:?}"),
    }
    assert_eq!(std::fs::read(&file).unwrap(), b"keep");

    let live = temp.path().join("live.sock");
    let alive = UnixListener::bind(&live).unwrap();
    let error = Listener::bind(&live).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("cannot listen on the socket {}", live.display())
    );
    match error {
        BindError::Bind { socket, .. } => assert_eq!(socket, live),
        other => panic!("expected Bind, found {other:?}"),
    }
    let (connected, accepted) = tokio::join!(UnixStream::connect(&live), alive.accept());
    connected.unwrap();
    accepted.unwrap();
}

/// Case 51 (T2, T6), with the request of design review 2, finding 17.
#[tokio::test(flavor = "local")]
async fn a_request_that_route_refuses_is_answered_without_the_dispatch() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch));

    let a = served
        .connect()
        .await
        .request(Method::GET, "/v1/run_start", b"")
        .await;
    assert_eq!(a.status, 405);
    assert_eq!(a.header("allow"), Some("POST"));
    assert_eq!(a.header("content-type"), Some("application/json"));
    assert_eq!(
        a.body,
        encode_error(&route("GET", "/v1/run_start").unwrap_err()).1
    );

    let a = served
        .connect()
        .await
        .request(Method::POST, "/v1/nope", b"{}")
        .await;
    assert_eq!(a.status, 404);
    assert_eq!(a.header("allow"), None);
    assert_eq!(a.header("content-type"), Some("application/json"));
    assert_eq!(
        a.body,
        encode_error(&route("POST", "/v1/nope").unwrap_err()).1
    );

    // The route decides before the length of the body does.
    let big = vec![b' '; MAX_REQUEST_BYTES + 1];
    let (status, body) = served.client().post("/v1/nope", big).await.unwrap();
    assert_eq!(status, 404);
    assert_eq!(error_of(&body).code, ErrorCode::UnknownCommand);

    // A query is part of the target.
    let (status, _) = served
        .client()
        .post("/v1/run_start?x=1", Vec::new())
        .await
        .unwrap();
    assert_eq!(status, 404);

    assert!(dispatch.calls.borrow().is_empty());
}

/// Case 52 (T3, T5, T6).
#[tokio::test(flavor = "local")]
async fn a_routed_request_is_dispatched_once_and_its_answer_is_passed_on_unchanged() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch));

    let a = served
        .connect()
        .await
        .request(Method::POST, "/v1/run_start", b"abc")
        .await;
    assert_eq!(a.status, 418);
    assert_eq!(a.body, b"xyz");
    assert_eq!(a.header("content-type"), Some("application/json"));
    assert_eq!(a.header("content-length"), Some("3"));
    assert_eq!(a.header("date"), None);

    let calls = dispatch.calls.borrow();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "run_start");
    assert_eq!(
        calls[0].1,
        Caller::Local {
            uid: pero_platform::current_uid()
        }
    );
    assert_eq!(calls[0].2, b"abc");
}

/// Case 53 (T4, K1).
#[tokio::test(flavor = "local")]
async fn a_body_beyond_the_limit_is_too_large_and_the_limit_itself_is_passed_on_whole() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch));

    let big = vec![b' '; MAX_REQUEST_BYTES + 1];
    let (status, body) = served.client().post("/v1/run_start", big).await.unwrap();
    assert_eq!(status, 413);
    let error = error_of(&body);
    assert_eq!(error.code, ErrorCode::TooLarge);
    assert_eq!(
        error.message,
        "the request of run_start has more than 1048576 bytes"
    );
    assert!(dispatch.calls.borrow().is_empty());

    let full = vec![b'x'; MAX_REQUEST_BYTES];
    let (status, body) = served
        .client()
        .post("/v1/run_start", full.clone())
        .await
        .unwrap();
    assert_eq!((status, body.as_slice()), (418, b"xyz".as_slice()));
    let calls = dispatch.calls.borrow();
    assert_eq!(calls.len(), 1);
    assert!(calls[0].2 == full);
}

/// Case 54 (T5).
#[tokio::test(flavor = "local")]
async fn answer_reads_the_request_calls_the_backend_and_writes_its_result() {
    let caller = Caller::Local { uid: 501 };
    let body = serde_json::to_vec(&request()).unwrap();

    for result in [Ok(run_response()), Err(conflict())] {
        let backend = Fixed::new(result.clone());
        let got = answer::<RunStartRequest, _>(&*backend, &caller, &body).await;
        assert_eq!(got, encode_response::<RunStartRequest>(&result));
        assert_eq!(*backend.calls.borrow(), [(caller.clone(), request())]);
    }

    let backend = Fixed::new(Ok(run_response()));
    let broken = br#"{"space":"#;
    let got = answer::<RunStartRequest, _>(&*backend, &caller, broken).await;
    let error = decode_request::<RunStartRequest>(broken).unwrap_err();
    assert_eq!(got, encode_error(&error));
    assert_eq!(got.0, 400);
    assert!(backend.calls.borrow().is_empty());
}

/// Case 55 (T7).
#[tokio::test(flavor = "local")]
async fn a_connection_carries_several_requests_and_connections_do_not_wait_for_each_other() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch));

    let mut one = served.connect().await;
    assert_eq!(
        one.request(Method::POST, "/v1/run_start", b"a")
            .await
            .status,
        418
    );
    assert_eq!(
        one.request(Method::POST, "/v1/run_start", b"b")
            .await
            .status,
        418
    );

    let mut first = served.connect().await;
    let waiting = tokio::task::spawn_local(async move {
        first.request(Method::POST, "/v1/run_start", b"wait").await
    });
    // The first request has reached the dispatch and waits there.
    while !dispatch.calls.borrow().iter().any(|call| call.2 == b"wait") {
        tokio::task::yield_now().await;
    }
    let mut second = served.connect().await;
    let a = second.request(Method::POST, "/v1/run_start", b"c").await;
    assert_eq!(a.status, 418);
    assert!(!waiting.is_finished());
    assert_eq!(dispatch.calls.borrow().len(), 4);

    dispatch.release.open();
    let a = waiting.await.unwrap();
    assert_eq!((a.status, a.body.as_slice()), (418, b"xyz".as_slice()));
}

/// Case 56 (T8).
#[tokio::test(flavor = "local")]
async fn serve_returns_and_removes_the_socket_file_when_shutdown_completes() {
    let served = start(Recording::new(418, b"xyz"));
    assert!(served.socket.exists());
    served
        .client()
        .post("/v1/run_start", Vec::new())
        .await
        .unwrap();

    served.shutdown.open();
    served.task.await.unwrap().unwrap();
    assert!(!served.socket.exists());
    assert!(served.temp.path().exists());
}

/// Case 57 (T9).
#[tokio::test(flavor = "local")]
async fn bytes_that_are_not_http_leave_the_server_serving() {
    let served = start(Recording::new(418, b"xyz"));

    let mut raw = std::os::unix::net::UnixStream::connect(&served.socket).unwrap();
    raw.write_all(b"this is not http\r\n\r\n").unwrap();
    drop(raw);

    let (status, body) = served
        .client()
        .post("/v1/run_start", b"abc".to_vec())
        .await
        .unwrap();
    assert_eq!((status, body.as_slice()), (418, b"xyz".as_slice()));
    assert!(!served.task.is_finished());
}

/// Case 58 (K1, C4).
#[tokio::test(flavor = "local")]
async fn post_returns_the_answer_or_says_what_failed() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch));
    assert_eq!(served.client().socket(), served.socket);

    let (status, body) = served
        .client()
        .post("/v1/run_start", b"abc".to_vec())
        .await
        .unwrap();
    assert_eq!((status, body.as_slice()), (418, b"xyz".as_slice()));
    assert_eq!(dispatch.calls.borrow()[0].2, b"abc");

    // The request is built before a connection is opened.
    let nowhere = served.temp.path().join("nowhere.sock");
    for client in [served.client(), Client::new(&nowhere)] {
        match client.post("/v1/a b", Vec::new()).await.unwrap_err() {
            ClientError::Request { target, .. } => assert_eq!(target, "/v1/a b"),
            other => panic!("expected Request, found {other:?}"),
        }
    }

    let error = Client::new(&nowhere)
        .post("/v1/run_start", Vec::new())
        .await
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        format!(
            "cannot connect to the daemon on the socket {}",
            nowhere.display()
        )
    );
    match error {
        ClientError::Connect { socket, .. } => assert_eq!(socket, nowhere),
        other => panic!("expected Connect, found {other:?}"),
    }

    // A listener that accepts one connection and closes it at once without an answer.
    let silent = served.temp.path().join("silent.sock");
    let listener = UnixListener::bind(&silent).unwrap();
    let client = Client::new(&silent);
    let (result, accepted) = tokio::join!(client.post("/v1/run_start", Vec::new()), async {
        drop(listener.accept().await.unwrap());
    });
    let () = accepted;
    match result.unwrap_err() {
        ClientError::Transport { socket, target, .. } => {
            assert_eq!(socket, silent);
            assert_eq!(target, "/v1/run_start");
        }
        other => panic!("expected Transport, found {other:?}"),
    }
    assert_eq!(dispatch.calls.borrow().len(), 1);
}

/// A `Dispatch` that answers 200 with a body that is no answer of a command.
struct Nonsense;

impl Dispatch for Nonsense {
    async fn dispatch(
        &self,
        _command: &'static CommandInfo,
        _caller: &Caller,
        _body: &[u8],
    ) -> (u16, Vec<u8>) {
        (200, b"nonsense".to_vec())
    }
}

/// Case 59 (K2).
#[tokio::test(flavor = "local")]
async fn call_returns_the_answer_of_the_command_or_its_error() {
    let served = start(Fixed::new(Ok(run_response())));
    let response = served.client().call(&request()).await.unwrap();
    assert_eq!(response, run_response());

    let served = start(Fixed::new(Err(conflict())));
    match served.client().call(&request()).await.unwrap_err() {
        ClientError::Response(ResponseError::Api(error)) => assert_eq!(error, conflict()),
        other => panic!("expected Api, found {other:?}"),
    }

    let served = start(Rc::new(Nonsense));
    match served.client().call(&request()).await.unwrap_err() {
        ClientError::Response(ResponseError::Malformed {
            command, status, ..
        }) => {
            assert_eq!((command, status), ("run_start", 200));
        }
        other => panic!("expected Malformed, found {other:?}"),
    }
}

/// A writer that fails.
struct Broken;

impl Write for Broken {
    fn write(&mut self, _bytes: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("broken"))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Case 60 (C1).
#[tokio::test(flavor = "local")]
async fn run_prints_the_run_id_alone_and_does_not_hide_a_failure() {
    let args = || RunArgs {
        space: space(),
        workflow: workflow(),
    };

    let backend = Fixed::new(Ok(run_response()));
    let served = start(Rc::clone(&backend));
    let mut out = Vec::new();
    run(args(), &served.client(), &mut out).await.unwrap();
    assert_eq!(out, format!("{}\n", RunId::new(t0(), 7)).into_bytes());
    {
        let calls = backend.calls.borrow();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].1, request());
        assert!(calls[0].1.params.is_empty());
    }

    let error = run(args(), &served.client(), &mut Broken)
        .await
        .unwrap_err();
    assert!(matches!(error, CliError::Output(_)));
    assert_eq!(error.to_string(), "cannot write the output");

    let served = start(Fixed::new(Err(conflict())));
    let mut out = Vec::new();
    let error = run(args(), &served.client(), &mut out).await.unwrap_err();
    assert!(matches!(error, CliError::Client(_)));
    assert_eq!(error.to_string(), "the workflow hello is paused");
    assert!(out.is_empty());
}

/// Case 83 (T2, T4, T7).
#[tokio::test(flavor = "local")]
async fn a_connection_is_used_again_after_a_refused_request_with_a_body() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch));

    let mut conn = served.connect().await;
    let a = conn
        .request(Method::POST, "/v1/nope", &vec![b' '; 100_000])
        .await;
    assert_eq!(a.status, 404);
    let a = conn.request(Method::POST, "/v1/run_start", b"abc").await;
    assert_eq!((a.status, a.body.as_slice()), (418, b"xyz".as_slice()));

    let calls = dispatch.calls.borrow();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].2, b"abc");
}

/// Every command of the table is routed to the dispatch with its own entry (T5).
#[tokio::test(flavor = "local")]
async fn every_command_of_the_table_reaches_the_dispatch() {
    let dispatch = Recording::new(200, b"{}");
    let served = start(Rc::clone(&dispatch));
    for info in COMMANDS {
        let target = format!("/v1/{}", info.name);
        served.client().post(&target, Vec::new()).await.unwrap();
    }
    let names: Vec<&str> = dispatch.calls.borrow().iter().map(|call| call.0).collect();
    let expected: Vec<&str> = COMMANDS.iter().map(|info| info.name).collect();
    assert_eq!(names, expected);
}
