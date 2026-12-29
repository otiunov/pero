//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::collections::BTreeMap;
use std::future::poll_fn;
use std::io::{ErrorKind, Read, Write};
use std::net::Shutdown;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Poll, Waker};

use pero_acceptance::{
    Daemon, HttpAnswer, Output, Sandbox, Served, WATCHDOG, http_request, t0, tree,
};
use pero_api::server::{Dispatch, Limits, SocketAccess};
use pero_contracts::api::{
    ApiError, Caller, CommandInfo, ErrorCode, WorkflowSchemaRequest, command_path, decode_response,
    encode_error, route,
};
use pero_contracts::workflow::workflow_schema;
use pero_contracts::{Duration, ManualClock, Timestamp};
use pero_platform::current_uid;

// ---------------------------------------------------------------------------------------
// Values of the conventions
// ---------------------------------------------------------------------------------------

/// The workflow file HELLO of 020.
pub const HELLO: &str = "\
format: 1
name: hello
steps:
  - id: hello
    run: echo hello > hello.txt
    timeout: 1m
";

/// `REQ` of the test cases: 35 bytes.
pub const REQ: &[u8] = br#"{"space":"demo","workflow":"hello"}"#;

/// The length of the answer body of the script for the body `big`.
pub const BIG_BYTES: usize = 4_194_304;

/// The message of `decode_request` for a body that is no JSON object.
pub fn not_an_object(name: &str) -> String {
    format!("the request of {name} is not valid: expected a JSON object")
}

/// `T(n)` of the test cases: `t0()` plus `n` seconds.
pub fn t(seconds: u64) -> Timestamp {
    t0().checked_add(secs(seconds)).unwrap()
}

/// A length of time of `seconds` seconds.
pub fn secs(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

/// `me` of the test cases: the caller that the server builds for a connection of the test.
pub fn me() -> Caller {
    Caller::Local { uid: current_uid() }
}

/// The text of a path, which the sandbox keeps valid UTF-8.
pub fn text_of(path: &Path) -> &str {
    path.to_str().unwrap()
}

// ---------------------------------------------------------------------------------------
// Files
// ---------------------------------------------------------------------------------------

/// Whether the path itself, without following a link, names a socket.
pub fn is_socket(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_socket())
}

/// Whether the path names nothing: no file, no folder, no link.
pub fn names_nothing(path: &Path) -> bool {
    matches!(
        std::fs::symlink_metadata(path),
        Err(error) if error.kind() == ErrorKind::NotFound
    )
}

/// The permission bits of what the path itself names: `mode & 0o7777`.
pub fn mode_of(path: &Path) -> u32 {
    std::fs::symlink_metadata(path)
        .unwrap()
        .permissions()
        .mode()
        & 0o7777
}

/// Whether the path itself names a folder without an entry.
pub fn is_empty_folder(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_dir())
        && std::fs::read_dir(path).unwrap().next().is_none()
}

/// `data(sb)` of the test cases. “Nothing is created” means that the tree taken before an
/// action equals the one taken after it.
pub fn data(sb: &Sandbox) -> BTreeMap<String, Option<Vec<u8>>> {
    tree(sb.data_root())
}

// ---------------------------------------------------------------------------------------
// The daemon
// ---------------------------------------------------------------------------------------

/// The start of every protocol case: `sb` with `hello`, and `daemon`. The daemon comes
/// second, so it is dropped, and with that ended, before the sandbox goes.
pub fn started() -> (Sandbox, Daemon) {
    let sb = Sandbox::new();
    sb.write_workflow("demo", "hello", HELLO);
    let daemon = sb.start_daemon();
    (sb, daemon)
}

/// The lines of the standard error of a `pero` process that start with `pero: `.
pub fn error_lines(out: &Output) -> Vec<&str> {
    out.stderr
        .lines()
        .filter(|line| line.starts_with("pero: "))
        .collect()
}

/// The last line of the standard error of a `pero` process.
pub fn last_line(out: &Output) -> &str {
    out.stderr.lines().last().unwrap_or_default()
}

/// A daemon that did not start: the code 1, and exactly one line that starts with `pero: `,
/// which is the last line and is `line`.
pub fn assert_start_failed_with(out: &Output, line: &str) {
    assert_eq!(out.code, Some(1), "{out:?}");
    assert_eq!(error_lines(out), [line], "{out:?}");
    assert_eq!(last_line(out), line, "{out:?}");
}

/// Whether one line of the text holds every one of the parts.
pub fn has_line(text: &str, parts: &[&str]) -> bool {
    text.lines()
        .any(|line| parts.iter().all(|part| line.contains(part)))
}

// ---------------------------------------------------------------------------------------
// Requests and answers
// ---------------------------------------------------------------------------------------

/// `post(name, body)` of the test cases.
pub fn post(sb: &Sandbox, name: &str, body: &[u8]) -> HttpAnswer {
    http_request(sb.socket(), "POST", &command_path(name), &[], body)
}

/// `get(body)` of the cases 40 to 57: a request of the command `daemon_status`.
pub fn get(sb: &Sandbox, body: &[u8]) -> HttpAnswer {
    http_request(sb.socket(), "POST", "/v1/daemon_status", &[], body)
}

/// `err(code, message)` of the test cases: a status and a body.
pub fn err(code: ErrorCode, message: &str) -> (u16, Vec<u8>) {
    encode_error(&ApiError::new(code, message))
}

/// `route_err(method, target)` of the test cases.
pub fn route_err(method: &str, target: &str) -> (u16, Vec<u8>) {
    encode_error(&route(method, target).unwrap_err())
}

/// A body as text, for a message.
fn shown(body: &[u8]) -> String {
    let end = body.len().min(600);
    String::from_utf8_lossy(&body[..end]).into_owned()
}

/// “`a` is `expected`”: the status and the body of the answer are that pair.
#[track_caller]
pub fn assert_is(answer: &HttpAnswer, expected: &(u16, Vec<u8>)) {
    assert_eq!(
        (answer.status, shown(&answer.body)),
        (expected.0, shown(&expected.1))
    );
    assert_eq!(answer.body, expected.1);
}

/// “`a` is 200 with `{}`”: what the script answers by default.
#[track_caller]
pub fn assert_ok_empty(answer: &HttpAnswer) {
    assert_is(answer, &(200, b"{}".to_vec()));
}

/// “`a` is the schema”: the status is 200, and the body reads as the answer of
/// `workflow_schema` whose `schema` equals `SCHEMA`.
#[track_caller]
pub fn assert_schema(answer: &HttpAnswer) {
    assert_eq!(answer.status, 200, "{}", shown(&answer.body));
    let response = decode_response::<WorkflowSchemaRequest>(200, &answer.body).unwrap();
    assert_eq!(response.schema, workflow_schema());
}

/// “The daemon still serves”: `post("workflow_schema", b"")` is the schema.
#[track_caller]
pub fn assert_serves(sb: &Sandbox) {
    assert_schema(&post(sb, "workflow_schema", b""));
}

/// `head(target, extra)` of the test cases: `extra` is zero or more header lines, each with
/// its `\r\n`.
pub fn head(target: &str, extra: &str) -> Vec<u8> {
    format!("POST {target} HTTP/1.1\r\nHost: pero\r\n{extra}\r\n").into_bytes()
}

/// A whole request to `target` with this body and its `Content-Length`.
pub fn request(target: &str, body: &[u8]) -> Vec<u8> {
    let mut bytes = head(target, &format!("Content-Length: {}\r\n", body.len()));
    bytes.extend_from_slice(body);
    bytes
}

/// “A request with the body …” of the cases 40 to 57: a whole request to
/// `/v1/daemon_status`.
pub fn status_request(body: &[u8]) -> Vec<u8> {
    request("/v1/daemon_status", body)
}

// ---------------------------------------------------------------------------------------
// `raw`: a connection of the test
// ---------------------------------------------------------------------------------------

/// `raw` of the test cases: a blocking connection to the socket, with a read timeout and a
/// write timeout of `WATCHDOG`.
pub struct Raw {
    stream: UnixStream,
}

impl Raw {
    pub fn connect(socket: &Path) -> Raw {
        let stream = match UnixStream::connect(socket) {
            Ok(stream) => stream,
            Err(error) => panic!("cannot connect to the socket {}: {error}", socket.display()),
        };
        stream.set_read_timeout(Some(WATCHDOG)).unwrap();
        stream.set_write_timeout(Some(WATCHDOG)).unwrap();
        Raw { stream }
    }

    /// Writes the bytes with one `write_all` and ignores an error of the write: whether the
    /// peer takes the bytes is its business, and it may close before it has read them.
    pub fn send(&mut self, bytes: &[u8]) {
        let _ = self.stream.write_all(bytes);
    }

    /// Closes the sending side. An error is ignored, as in `send`.
    pub fn close_sending(&self) {
        let _ = self.stream.shutdown(Shutdown::Write);
    }

    /// Reads exactly `count` bytes. The end of the connection, an error and the timeout fail
    /// the test.
    #[track_caller]
    pub fn read_exactly(&mut self, count: usize) -> Vec<u8> {
        let mut bytes = vec![0_u8; count];
        if let Err(error) = self.stream.read_exact(&mut bytes) {
            panic!("cannot read {count} bytes from the connection: {error}");
        }
        bytes
    }

    /// `raw.rest()`: reads until the connection ends or a read fails with an error that is
    /// not the timeout, and returns the bytes read. A timeout fails the test. On Linux a
    /// connection that the peer closed with unread bytes ends with “connection reset” after
    /// the bytes that were sent.
    #[track_caller]
    pub fn rest(&mut self) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut chunk = vec![0_u8; 65_536];
        loop {
            match self.stream.read(&mut chunk) {
                Ok(0) => return bytes,
                Ok(count) => bytes.extend_from_slice(&chunk[..count]),
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) => {
                    let timed_out =
                        matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut);
                    assert!(
                        !timed_out,
                        "the connection was kept open after {} bytes: {error}",
                        bytes.len()
                    );
                    return bytes;
                }
            }
        }
    }

    /// `raw.closed()`: one read that does not block. The end of the connection or an error
    /// that is not “would block” gives `Some(())`, “would block” gives `None`, and a byte
    /// fails the test.
    #[track_caller]
    pub fn closed(&mut self) -> Option<()> {
        self.stream.set_nonblocking(true).unwrap();
        let mut byte = [0_u8; 1];
        let read = self.stream.read(&mut byte);
        self.stream.set_nonblocking(false).unwrap();
        match read {
            Ok(0) => Some(()),
            Ok(_) => panic!("a byte came on a connection that gets no answer"),
            Err(error)
                if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) =>
            {
                None
            }
            Err(_) => Some(()),
        }
    }
}

/// The head of an answer: the status line and the header lines.
struct AnswerHead {
    /// `HTTP/1.0` or `HTTP/1.1`.
    version: String,
    status: u16,
    /// The headers in the order of the answer, the names in lower case.
    headers: Vec<(String, String)>,
    /// The number of bytes of the head, the empty line included.
    len: usize,
}

impl AnswerHead {
    /// The `content-length` of the head, when it has one that is a number.
    fn content_length(&self) -> Option<usize> {
        self.headers
            .iter()
            .find(|(name, _)| name == "content-length")
            .and_then(|(_, value)| value.parse().ok())
    }
}

/// Reads the bytes as the head of an HTTP/1 answer that is followed by anything.
fn answer_head(bytes: &[u8]) -> Option<AnswerHead> {
    let end = bytes.windows(4).position(|window| window == b"\r\n\r\n")?;
    let text = std::str::from_utf8(&bytes[..end]).ok()?;
    let mut lines = text.split("\r\n");
    let mut status_line = lines.next()?.splitn(3, ' ');
    let version = status_line.next()?;
    let status = status_line.next()?;
    if !matches!(version, "HTTP/1.0" | "HTTP/1.1") || status.len() != 3 {
        return None;
    }
    let mut headers = Vec::new();
    for line in lines {
        let (name, value) = line.split_once(':')?;
        headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
    }
    Some(AnswerHead {
        version: version.to_owned(),
        status: status.parse().ok()?,
        headers,
        len: end + 4,
    })
}

/// “`raw.rest()` is one answer”: the bytes are exactly one HTTP/1.1 answer, with a body of
/// as many bytes as `content-length` says and nothing after it.
#[track_caller]
pub fn one_answer(bytes: &[u8]) -> HttpAnswer {
    let Some(head) = answer_head(bytes) else {
        panic!(
            "{} bytes that are not one HTTP/1.1 answer: {:?}",
            bytes.len(),
            shown(bytes)
        );
    };
    assert_eq!(head.version, "HTTP/1.1", "{:?}", shown(bytes));
    let Some(length) = head.content_length() else {
        panic!("the answer has no content-length: {:?}", shown(bytes));
    };
    let body = &bytes[head.len..];
    assert_eq!(
        body.len(),
        length,
        "the body of one answer has as many bytes as its content-length says, and nothing follows it: {:?}",
        shown(bytes)
    );
    HttpAnswer {
        status: head.status,
        headers: head.headers,
        body: body.to_vec(),
    }
}

/// “`raw.rest()` is empty, or it is a refusal of `hyper`”: no byte, or one status line with
/// the status 400, 414 or 431, header lines and an empty line, followed by no byte or by as
/// many bytes as a `content-length` of the head says.
#[track_caller]
pub fn assert_empty_or_refusal(bytes: &[u8]) {
    if bytes.is_empty() {
        return;
    }
    let Some(head) = answer_head(bytes) else {
        panic!(
            "{} bytes that are neither nothing nor a refusal: {:?}",
            bytes.len(),
            shown(bytes)
        );
    };
    assert!(matches!(head.status, 400 | 414 | 431), "{:?}", shown(bytes));
    let after = bytes.len() - head.len;
    assert!(
        after == 0 || Some(after) == head.content_length(),
        "{:?}",
        shown(bytes)
    );
}

// ---------------------------------------------------------------------------------------
// `Script`: the dispatch of the cases 40 to 57
// ---------------------------------------------------------------------------------------

/// One call of the script: the name of the command, the caller and the body.
pub type Call = (String, Caller, Vec<u8>);

#[derive(Default)]
struct ScriptState {
    record: Vec<Call>,
    started: usize,
    finished: usize,
    dropped: usize,
    /// Whether the test has called `open`.
    open: bool,
    /// The wakers of the calls that wait for `open`.
    waiting: Vec<Waker>,
}

/// `Script` of the test cases: a `Dispatch` that does not read a body as a request and that
/// shares its counters with the test thread. Its clones share one state.
///
/// What a call returns depends on the body: `wait` waits until the test calls `open` and
/// returns `(200, b"{}")`; `big` returns `(200, body)` with `BIG_BYTES` bytes `x`; `panic`
/// panics; `status <n>` returns `(n, b"xyz")`; anything else returns `(200, b"{}")`.
#[derive(Clone, Default)]
pub struct Script {
    state: Arc<Mutex<ScriptState>>,
}

impl Script {
    pub fn new() -> Script {
        Script::default()
    }

    fn lock(&self) -> MutexGuard<'_, ScriptState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Lets every call with the body `wait` return, those that wait and those that come.
    pub fn open(&self) {
        let waiting = {
            let mut state = self.lock();
            state.open = true;
            std::mem::take(&mut state.waiting)
        };
        for waker in waiting {
            waker.wake();
        }
    }

    /// The number of calls that have started.
    pub fn started(&self) -> usize {
        self.lock().started
    }

    /// The number of calls that returned.
    pub fn finished(&self) -> usize {
        self.lock().finished
    }

    /// The number of calls whose future was dropped before it returned.
    pub fn dropped(&self) -> usize {
        self.lock().dropped
    }

    /// The number of calls that have started and neither returned nor been dropped.
    pub fn in_flight(&self) -> usize {
        let state = self.lock();
        state.started - state.finished - state.dropped
    }

    /// Every call so far, in the order in which the calls started.
    pub fn record(&self) -> Vec<Call> {
        self.lock().record.clone()
    }

    /// Completes once the test has called `open`.
    async fn opened(&self) {
        poll_fn(|context| {
            let mut state = self.lock();
            if state.open {
                Poll::Ready(())
            } else {
                state.waiting.push(context.waker().clone());
                Poll::Pending
            }
        })
        .await;
    }
}

/// One call that has started. Dropped before `returned`, it counts as dropped: that is the
/// future of a call that the server dropped, and the call that panics.
struct Running<'a> {
    script: &'a Script,
    returned: bool,
}

impl Running<'_> {
    fn returned(&mut self) {
        self.returned = true;
        self.script.lock().finished += 1;
    }
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        if !self.returned {
            self.script.lock().dropped += 1;
        }
    }
}

impl Dispatch for Script {
    async fn dispatch(
        &self,
        command: &'static CommandInfo,
        caller: &Caller,
        body: &[u8],
    ) -> (u16, Vec<u8>) {
        {
            let mut state = self.lock();
            state
                .record
                .push((command.name.to_owned(), caller.clone(), body.to_vec()));
            state.started += 1;
        }
        let mut running = Running {
            script: self,
            returned: false,
        };

        let status = std::str::from_utf8(body)
            .ok()
            .and_then(|text| text.strip_prefix("status "))
            .and_then(|number| number.parse::<u16>().ok());
        let answer = match (body, status) {
            (b"wait", _) => {
                self.opened().await;
                (200, b"{}".to_vec())
            }
            (b"big", _) => (200, vec![b'x'; BIG_BYTES]),
            (b"panic", _) => panic!("the script was asked to panic"),
            (_, Some(status)) => (status, b"xyz".to_vec()),
            _ => (200, b"{}".to_vec()),
        };

        running.returned();
        answer
    }
}

/// The start of the cases 40 to 57: a sandbox, which only gives the socket path and the
/// temporary folder, a clock at `t0()`, a script, and the script served on the socket of the
/// sandbox with `SocketAccess::Owner` and these limits.
///
/// The server comes last, so it is dropped first, which begins its stop, before the folder
/// of the sandbox goes.
pub fn serve_with(limits: Limits) -> (Sandbox, ManualClock, Script, Served) {
    let sb = Sandbox::new();
    let clock = ManualClock::new(t0());
    let script = Script::new();
    let served = serve_script(&sb, SocketAccess::Owner, &clock, limits, &script);
    (sb, clock, script, served)
}

/// `serve_with(Limits::default())`: `served` of the test cases.
pub fn serve() -> (Sandbox, ManualClock, Script, Served) {
    serve_with(Limits::default())
}

/// Serves a clone of the script on the socket of the sandbox.
pub fn serve_script(
    sb: &Sandbox,
    access: SocketAccess,
    clock: &ManualClock,
    limits: Limits,
    script: &Script,
) -> Served {
    let script = script.clone();
    Served::start(sb.socket(), access, clock.clone(), limits, move || script)
}
