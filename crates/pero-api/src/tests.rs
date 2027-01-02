//! Unit tests of `pero-api`. This file holds what the tests share and the tests of the client
//! and of the command `pero run` (cases 58 to 60 of 020-skeleton); the tests of the server
//! are in `tests/server.rs`, `tests/socket.rs` and `tests/limits.rs`, and the tests of the stub
//! engine in `tests/stub.rs`. The unit cases of the `pero mcp` bridge are in `tests/mcp.rs`.
//!
//! No test waits for time: each waits for a future of its own process, and time is a
//! `ManualClock`. A wait of a helper is bounded by a count of passes, `MAX_PASSES`, and reads
//! no time (154, T1), and so is every wait of a test on a call of the client or of a command
//! of the CLI (156, UT1). No request body has more than `MAX_REQUEST_BYTES + 1` bytes. Every
//! socket is in a temporary folder of its test. No test prints: a test that cannot run as the
//! user id 0 reports that through `skipped_for_root` (156, UT2).

mod cli_commands;
mod cli_run_changes;
mod limits;
mod mcp;
mod queries;
mod server;
mod socket;
mod stub;
mod stub_log;
mod stub_reload;
mod stub_run_changes;
mod stub_runs;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::future::{Future, poll_fn};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Poll, Waker};

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::client::conn::http1::SendRequest;
use hyper::header::HeaderMap;
use hyper::{Method, Request};
use hyper_util::rt::TokioIo;
use pero_contracts::api::{
    ApiError, Caller, CommandInfo, ErrorBody, ErrorCode, Handle, ResponseError, RunResponse,
    RunStartRequest, RunSummary,
};
use pero_contracts::state::{Actor, RunContext, RunState, RunStatus, StateFile, Trigger};
use pero_contracts::{
    ContentHash, Interval, ManualClock, RunId, SharedClock, SpaceName, Timestamp, WorkflowName,
};
use tokio::net::{UnixListener, UnixStream};
use tokio::task::JoinHandle;

use crate::cli::{CliError, OutputArgs, RunArgs, run};
use crate::client::{Client, ClientError};
use crate::server::{Dispatch, Limits, Listener, SocketAccess, answer, serve};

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
/// `wait` is answered only after the release, and one with the body `panic` panics.
struct Recording {
    status: u16,
    body: Vec<u8>,
    calls: RefCell<Vec<(&'static str, Caller, Vec<u8>)>>,
    release: Gate,
    /// The calls that returned.
    finished: Cell<usize>,
    /// The calls whose future was dropped before it returned.
    dropped: Cell<usize>,
}

impl Recording {
    fn new(status: u16, body: &[u8]) -> Rc<Recording> {
        Rc::new(Recording {
            status,
            body: body.to_vec(),
            calls: RefCell::new(Vec::new()),
            release: Gate::default(),
            finished: Cell::new(0),
            dropped: Cell::new(0),
        })
    }

    fn started(&self) -> usize {
        self.calls.borrow().len()
    }
}

/// Counts a call that is dropped before it has returned.
struct Call<'a> {
    of: &'a Recording,
    returned: bool,
}

impl Drop for Call<'_> {
    fn drop(&mut self) {
        let count = if self.returned {
            &self.of.finished
        } else {
            &self.of.dropped
        };
        count.set(count.get() + 1);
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
        let mut call = Call {
            of: self,
            returned: false,
        };
        if body == b"wait" {
            self.release.opened().await;
        }
        if body == b"panic" {
            panic!("the dispatch of a test was asked to panic");
        }
        call.returned = true;
        (self.status, self.body.clone())
    }
}

/// A running `serve` on a socket in a temporary folder, with the clock of the test.
struct Served {
    temp: tempfile::TempDir,
    socket: PathBuf,
    clock: ManualClock,
    shutdown: Rc<Gate>,
    task: JoinHandle<()>,
}

/// A socket path in a new temporary folder. The path is short enough for a socket.
fn socket_in_temp() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let socket = temp.path().join("s.sock");
    (temp, socket)
}

fn shared(clock: &ManualClock) -> SharedClock {
    Arc::new(clock.clone())
}

/// Serves the dispatch for the user of the test alone, with the limits of the product.
async fn start<D: Dispatch + 'static>(dispatch: Rc<D>) -> Served {
    start_with(dispatch, SocketAccess::Owner, Limits::default()).await
}

async fn start_with<D: Dispatch + 'static>(
    dispatch: Rc<D>,
    access: SocketAccess,
    limits: Limits,
) -> Served {
    let (temp, socket) = socket_in_temp();
    let listener = Listener::bind(&socket, access).await.unwrap();
    assert_eq!(listener.socket(), socket);
    let clock = ManualClock::new(t0());
    let shutdown = Rc::new(Gate::default());
    let gate = Rc::clone(&shutdown);
    let time = shared(&clock);
    let task = tokio::task::spawn_local(async move {
        serve(listener, dispatch, time, limits, gate.opened()).await;
    });
    Served {
        temp,
        socket,
        clock,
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

    /// Completes the `shutdown` and waits until `serve` has returned.
    async fn stop(self) {
        self.shutdown.open();
        ended(self.task).await;
    }
}

/// The number of passes after which a wait of a helper gives up (154, T1 and T3). A pass is
/// one `tokio::task::yield_now().await`; no bound reads a time.
const MAX_PASSES: usize = 100_000;

/// The wait, or a panic that names what was waited for when the wait is not over after
/// `MAX_PASSES` passes. The wait is polled first in every pass, so one that is ready never
/// loses to the count.
async fn bounded<T>(what: &str, wait: impl Future<Output = T>) -> T {
    let passes = async {
        for _ in 0..MAX_PASSES {
            tokio::task::yield_now().await;
        }
    };
    tokio::select! {
        biased;
        value = wait => value,
        () = passes => panic!("gave up after {MAX_PASSES} passes waiting for {what}"),
    }
}

/// Lets the other tasks of the runtime run until the condition holds. It waits for no time:
/// every pass hands the thread to the tasks that are ready and to the events of the system.
/// `what` names what the test waits for at that place.
async fn until(what: &str, mut condition: impl FnMut() -> bool) {
    for _ in 0..MAX_PASSES {
        if condition() {
            return;
        }
        tokio::task::yield_now().await;
    }
    assert!(
        condition(),
        "gave up after {MAX_PASSES} passes waiting for {what}"
    );
}

/// Waits for the end of the test server, which is a task of the test.
async fn ended(task: JoinHandle<()>) {
    bounded("the end of the test server", task).await.unwrap();
}

/// Whether the test is skipped because it runs as the user id 0, for which it cannot run;
/// `why` is the reason, such as `which no mode keeps out`. A test calls it before it prepares
/// anything. For the user id 0 it says so on the standard error of the process, which the
/// test harness does not capture, and for every other user id it writes nothing: such a test
/// runs, and a preparation of it that fails is a failure and never a skip.
fn skipped_for_root(test: &str, why: &str) -> bool {
    if pero_platform::current_uid() != 0 {
        return false;
    }
    writeln!(
        std::io::stderr(),
        "{test}: skipped for the user id 0, {why}"
    )
    .unwrap();
    true
}

/// Lets every task that is ready run, a fixed number of passes. Used only before an
/// assertion that something has not happened, at a moment at which it cannot have happened.
async fn settle() {
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
}

/// Writes all the bytes on a connection of the test.
async fn send(stream: &UnixStream, mut bytes: &[u8]) {
    bounded("the peer to take the bytes of a connection", async {
        while !bytes.is_empty() {
            stream.writable().await.unwrap();
            match stream.try_write(bytes) {
                Ok(count) => bytes = &bytes[count..],
                Err(error) if error.kind() == ErrorKind::WouldBlock => {}
                Err(error) => panic!("cannot write to the connection: {error}"),
            }
        }
    })
    .await;
}

/// Reads a connection of the test until it ends, by its end or by an error of the system.
async fn rest(stream: &UnixStream) -> Vec<u8> {
    bounded("the end of a connection", async {
        let mut bytes = Vec::new();
        let mut chunk = vec![0_u8; 65_536];
        loop {
            if stream.readable().await.is_err() {
                return bytes;
            }
            match stream.try_read(&mut chunk) {
                Ok(0) => return bytes,
                Ok(count) => bytes.extend_from_slice(&chunk[..count]),
                Err(error) if error.kind() == ErrorKind::WouldBlock => {}
                Err(_) => return bytes,
            }
        }
    })
    .await
}

/// A whole request with this method, this target and this body.
fn request_bytes(method: &str, target: &str, body: &[u8]) -> Vec<u8> {
    let mut bytes = format!(
        "{method} {target} HTTP/1.1\r\nHost: pero\r\nContent-Length: {}\r\n\r\n",
        body.len()
    )
    .into_bytes();
    bytes.extend_from_slice(body);
    bytes
}

/// The status and the body of the one answer that the bytes are.
fn one_answer(bytes: &[u8]) -> (u16, Vec<u8>) {
    let end = bytes
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .unwrap_or_else(|| panic!("no answer: {:?}", String::from_utf8_lossy(bytes)));
    let head = std::str::from_utf8(&bytes[..end]).unwrap();
    let status = head.split(' ').nth(1).unwrap().parse().unwrap();
    let length: usize = head
        .lines()
        .find_map(|line| line.strip_prefix("content-length: "))
        .unwrap()
        .parse()
        .unwrap();
    let body = &bytes[end + 4..];
    assert_eq!(body.len(), length, "{:?}", String::from_utf8_lossy(bytes));
    (status, body.to_vec())
}

/// A request on a connection of its own and everything that comes back. A server that
/// closes the connection before it has taken the request ends the writing, and what came
/// back is read all the same.
async fn exchange(socket: &Path, request: &[u8]) -> Vec<u8> {
    let stream = bounded("the server to take a request", async {
        let stream = UnixStream::connect(socket).await.unwrap();
        let mut bytes = request;
        while !bytes.is_empty() {
            if stream.writable().await.is_err() {
                break;
            }
            match stream.try_write(bytes) {
                Ok(count) => bytes = &bytes[count..],
                Err(error) if error.kind() == ErrorKind::WouldBlock => {}
                Err(_) => break,
            }
        }
        stream
    })
    .await;
    rest(&stream).await
}

/// The records of the log that the server wrote on the thread of the test. A test of the
/// runtime `local` runs every task on its own thread, so each test sees its own records.
mod captured {
    use std::cell::RefCell;
    use std::sync::Once;

    use log::{Level, LevelFilter, Log, Metadata, Record};

    thread_local! {
        static RECORDS: RefCell<Vec<(Level, String)>> = const { RefCell::new(Vec::new()) };
    }

    struct Capture;

    impl Log for Capture {
        fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
            true
        }

        fn log(&self, record: &Record<'_>) {
            if record.target().starts_with("pero_api") {
                RECORDS.with(|records| {
                    records
                        .borrow_mut()
                        .push((record.level(), record.args().to_string()));
                });
            }
        }

        fn flush(&self) {}
    }

    /// Starts to keep the records of this thread. Called first in a test that reads them.
    pub(super) fn start() {
        static INSTALL: Once = Once::new();
        INSTALL.call_once(|| {
            log::set_logger(&Capture).unwrap();
            log::set_max_level(LevelFilter::Debug);
        });
        RECORDS.with(|records| records.borrow_mut().clear());
    }

    /// The texts of the records of this thread at this level, in their order.
    pub(super) fn at(level: Level) -> Vec<String> {
        RECORDS.with(|records| {
            records
                .borrow()
                .iter()
                .filter(|(found, _)| *found == level)
                .map(|(_, text)| text.clone())
                .collect()
        })
    }
}

/// An error with its causes, joined by `: `.
fn chain(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

fn err(code: ErrorCode, message: &str) -> (u16, Vec<u8>) {
    pero_contracts::api::encode_error(&ApiError::new(code, message))
}

fn me() -> Caller {
    Caller::Local {
        uid: pero_platform::current_uid(),
    }
}

/// One connection of an HTTP/1 client, with the whole answer to look at.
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
    async fn open(socket: &Path) -> Conn {
        let (sender, connection) = bounded("a connection to the test server", async {
            let stream = UnixStream::connect(socket).await.unwrap();
            hyper::client::conn::http1::handshake(TokioIo::new(stream))
                .await
                .unwrap()
        })
        .await;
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
        bounded(
            "the answer to a request on a connection of the test",
            async {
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
            },
        )
        .await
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
        source_root: None,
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

/// Case 58 (K1, C4).
#[tokio::test(flavor = "local")]
async fn post_returns_the_answer_or_says_what_failed() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;
    assert_eq!(served.client().socket(), served.socket);

    let (status, body) = bounded(
        "the answer to a request of the client",
        served.client().post("/v1/run_start", b"abc".to_vec()),
    )
    .await
    .unwrap();
    assert_eq!((status, body.as_slice()), (418, b"xyz".as_slice()));
    assert_eq!(dispatch.calls.borrow()[0].2, b"abc");

    // The request is built before a connection is opened.
    let nowhere = served.temp.path().join("nowhere.sock");
    for client in [served.client(), Client::new(&nowhere)] {
        let refused = bounded(
            "the refusal of a target that is no target",
            client.post("/v1/a b", Vec::new()),
        )
        .await;
        match refused.unwrap_err() {
            ClientError::Request { target, .. } => assert_eq!(target, "/v1/a b"),
            other => panic!("expected Request, found {other:?}"),
        }
    }

    let error = bounded(
        "the refusal of a socket that does not exist",
        Client::new(&nowhere).post("/v1/run_start", Vec::new()),
    )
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
    let (result, accepted) = bounded(
        "the end of a request whose connection is closed without an answer",
        async {
            tokio::join!(client.post("/v1/run_start", Vec::new()), async {
                drop(listener.accept().await.unwrap());
            })
        },
    )
    .await;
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
    let served = start(Fixed::new(Ok(run_response()))).await;
    let response = bounded(
        "the answer of the command",
        served.client().call(&request()),
    )
    .await
    .unwrap();
    assert_eq!(response, run_response());

    let served = start(Fixed::new(Err(conflict()))).await;
    let refused = bounded("the error of the command", served.client().call(&request())).await;
    match refused.unwrap_err() {
        ClientError::Response(ResponseError::Api(error)) => assert_eq!(error, conflict()),
        other => panic!("expected Api, found {other:?}"),
    }

    let served = start(Rc::new(Nonsense)).await;
    let refused = bounded(
        "the answer that is no answer of the command",
        served.client().call(&request()),
    )
    .await;
    match refused.unwrap_err() {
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
        output: OutputArgs::default(),
        params: crate::cli::ParamArgs::default(),
    };

    let backend = Fixed::new(Ok(run_response()));
    let served = start(Rc::clone(&backend)).await;
    let mut out = Vec::new();
    bounded(
        "the command of the CLI that starts a run",
        run(args(), &served.client(), &mut out),
    )
    .await
    .unwrap();
    assert_eq!(out, format!("{}\n", RunId::new(t0(), 7)).into_bytes());
    {
        let calls = backend.calls.borrow();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].1, request());
        assert!(calls[0].1.params.is_empty());
    }

    let error = bounded(
        "the command of the CLI whose output fails",
        run(args(), &served.client(), &mut Broken),
    )
    .await
    .unwrap_err();
    assert!(matches!(error, CliError::Output(_)));
    assert_eq!(error.to_string(), "cannot write the output");

    let served = start(Fixed::new(Err(conflict()))).await;
    let mut out = Vec::new();
    let error = bounded(
        "the command of the CLI that the daemon refuses",
        run(args(), &served.client(), &mut out),
    )
    .await
    .unwrap_err();
    assert!(matches!(error, CliError::Client(_)));
    assert_eq!(error.to_string(), "the workflow hello is paused");
    assert!(out.is_empty());
}

/// 154, case 64 (T1, T2): a condition that never holds ends the wait with a panic that names
/// what was waited for.
#[tokio::test(flavor = "local")]
#[should_panic(expected = "gave up after 100000 passes waiting for a condition that never holds")]
async fn until_gives_up_after_its_passes() {
    until("a condition that never holds", || false).await;
}

/// 154, case 64 (T1): a peer that stays open and silent.
#[tokio::test(flavor = "local")]
#[should_panic(expected = "gave up after 100000 passes waiting for the end of a connection")]
async fn rest_gives_up_after_its_passes() {
    let (ours, _silent) = UnixStream::pair().unwrap();
    rest(&ours).await;
}

/// More bytes than the buffers of a socket hold, for a peer that never reads.
const MORE_THAN_THE_BUFFERS: usize = 4 * 1_048_576;

/// 154, case 64 (T1): a peer that never reads.
#[tokio::test(flavor = "local")]
#[should_panic(
    expected = "gave up after 100000 passes waiting for the peer to take the bytes of a connection"
)]
async fn send_gives_up_after_its_passes() {
    let (ours, _deaf) = UnixStream::pair().unwrap();
    send(&ours, &vec![0_u8; MORE_THAN_THE_BUFFERS]).await;
}

/// 154, case 64 (T1): a listener that never accepts, so that nothing reads the request.
#[tokio::test(flavor = "local")]
#[should_panic(expected = "gave up after 100000 passes waiting for the server to take a request")]
async fn exchange_gives_up_after_its_passes() {
    let (_temp, socket) = socket_in_temp();
    let _deaf = UnixListener::bind(&socket).unwrap();
    exchange(&socket, &vec![0_u8; MORE_THAN_THE_BUFFERS]).await;
}

/// 154, T1: a wait that is over is never cut short, also at the last pass, and the bound
/// reads no time.
#[tokio::test(flavor = "local")]
async fn a_wait_that_ends_is_not_cut_short() {
    assert_eq!(bounded("a ready value", async { 7 }).await, 7);
    let mut passes = 0;
    until("the last pass", || {
        passes += 1;
        passes > MAX_PASSES
    })
    .await;
    assert_eq!(passes, MAX_PASSES + 1);
}

/// 156, case 51 (UT2): a test is skipped for the user id 0 and for no other.
#[test]
fn a_test_is_skipped_for_the_user_id_0_alone() {
    assert_eq!(
        skipped_for_root("a test", "a reason"),
        pero_platform::current_uid() == 0
    );
}
