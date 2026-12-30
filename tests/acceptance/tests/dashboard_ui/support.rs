//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`.

use std::future::poll_fn;
use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpStream};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Poll, Waker};

use pero_acceptance::{
    HttpAnswer, Sandbox, Served, ServedUi, WATCHDOG, t0, tcp_connect, tcp_request, wait_for,
};
use pero_api::server::{Dispatch, Limits, SocketAccess};
use pero_contracts::api::{
    ApiError, Caller, CommandInfo, ErrorBody, ErrorCode, MAX_MESSAGE_CHARS, encode_error, route,
};
use pero_contracts::{Duration, ManualClock, Timestamp};
use pero_dashboard::{ENTROPY_BYTES, Keys, PageFile, UiLimits, page_files};
use pero_platform::current_uid;

// ---------------------------------------------------------------------------------------
// Values of the conventions
// ---------------------------------------------------------------------------------------

/// The texts of section 5.2 of the specification, without the line feed that ends each.
pub const HOST_TEXT: &str = "pero ui answers only requests for 127.0.0.1 or localhost";
pub const ORIGIN_TEXT: &str = "pero ui does not answer a request that another origin makes";
pub const KEY_TEXT: &str = "this link is not valid or was already opened: a link of pero ui opens once. If you are opening it for the first time, someone else opened it before you and reads the dashboard with your rights. Stop the running pero ui, then start it again for a new link";
pub const PAGE_TEXT: &str = "the dashboard has no such page";
pub const METHOD_TEXT: &str = "this address is read with GET";

/// The `Content-Type` of an answer with one of the texts.
pub const PLAIN: &str = "text/plain; charset=utf-8";
/// The `Content-Type` of an answer to an API request.
pub const JSON: &str = "application/json";

/// The four headers of H1, with the names in lower case.
pub const H1: [(&str, &str); 4] = [
    ("cache-control", "no-store"),
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "same-origin"),
    (
        "content-security-policy",
        "default-src 'self'; img-src 'self' data:; font-src 'self' data:; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'",
    ),
];

/// The headers that no answer has (H2), beside those whose name starts with
/// `access-control-`.
const NEVER: [&str; 5] = ["set-cookie", "date", "etag", "last-modified", "server"];

/// The length of the answer body of the script for the body `big`.
pub const BIG_BYTES: usize = 4_194_304;
/// The length of the answer body of the script for the body `big16`.
pub const BIG16_BYTES: usize = 16_777_216;

/// `T(n)` of the test cases: `t0()` plus `n` seconds.
pub fn t(seconds: u64) -> Timestamp {
    t0().checked_add(secs(seconds)).unwrap()
}

/// A length of time of `seconds` seconds.
pub fn secs(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

/// `E(n)` of the test cases: the entropy whose byte `i` is `(n + 37 * i) mod 256`.
pub fn e(n: usize) -> [u8; ENTROPY_BYTES] {
    std::array::from_fn(|i| u8::try_from((n + 37 * i) % 256).unwrap())
}

/// `me` of the test cases: the caller that the daemon builds for a connection of `ui`, which
/// runs as the user of the test.
pub fn me() -> Caller {
    Caller::Local { uid: current_uid() }
}

/// `SOCK` of the test cases: the text of the socket path, which the sandbox keeps valid
/// UTF-8.
pub fn sock(sb: &Sandbox) -> &str {
    sb.socket().to_str().unwrap()
}

/// `INDEX` of the test cases: the entry of `page_files()` with the path `index.html`.
pub fn index() -> &'static PageFile {
    match page_files().iter().find(|file| file.path == "index.html") {
        Some(file) => file,
        None => panic!("`page_files()` has no entry with the path index.html"),
    }
}

/// A lock that a panic of another thread does not take away.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

// ---------------------------------------------------------------------------------------
// `ui`: the server under test
// ---------------------------------------------------------------------------------------

/// `ui` of the test cases, with what the conventions name around it.
pub struct Ui {
    /// `pero_dashboard::ui` on its thread.
    pub served: ServedUi,
    /// `clock`: `ManualClock::new(t0())`. It counts the sleeps of this `ui` alone.
    pub clock: ManualClock,
    /// `p`: the port that the link names.
    pub port: u16,
    /// `H`: the text `127.0.0.1:<p>`.
    pub h: String,
    /// `K`: the link key of the entropy of the case.
    pub k: String,
    /// `S`: the session key of the entropy of the case.
    pub s: String,
}

impl Ui {
    /// `ServedUi::start(sb.socket(), 0, E(n), clock.clone(), UiLimits::default())`.
    pub fn start(sb: &Sandbox, n: usize) -> Ui {
        Ui::start_with(sb, n, UiLimits::default())
    }

    /// The same with other limits.
    pub fn start_with(sb: &Sandbox, n: usize, limits: UiLimits) -> Ui {
        // Before the first record of this `ui`.
        crate::listen();
        let clock = ManualClock::new(t0());
        let served = ServedUi::start(sb.socket(), 0, e(n), clock.clone(), limits);
        if let Some(result) = served.ended() {
            panic!("`ui` of case {n} returned at its start: {result:?}");
        }
        let port = served.port();
        let keys = Keys::from_entropy(e(n));
        Ui {
            served,
            clock,
            port,
            h: format!("127.0.0.1:{port}"),
            k: keys.link().to_owned(),
            s: keys.session().to_owned(),
        }
    }

    /// The target of the link: `/<K>`.
    pub fn entry(&self) -> String {
        format!("/{}", self.k)
    }

    /// A target of the session area: `/<S>/<rest>`.
    pub fn at(&self, rest: &str) -> String {
        format!("/{}/{rest}", self.s)
    }

    /// The target of an API request: `/<S>/api/v1/<name>`.
    pub fn api_target(&self, name: &str) -> String {
        format!("/{}/api/v1/{name}", self.s)
    }

    /// `req(method, target, extra, body)`: `tcp_request` with the header `Host: <H>` followed
    /// by `extra`.
    pub fn req(
        &self,
        method: &str,
        target: &str,
        extra: &[(&str, &str)],
        body: &[u8],
    ) -> HttpAnswer {
        let mut headers = vec![("Host", self.h.as_str())];
        headers.extend_from_slice(extra);
        tcp_request(self.port, method, target, &headers, body)
    }

    /// `get(target)`: `req("GET", target, &[], b"")`.
    pub fn get(&self, target: &str) -> HttpAnswer {
        self.req("GET", target, &[], b"")
    }

    /// `api(name, body)`: `req("POST", "/<S>/api/v1/<name>", &[], body)`.
    pub fn api(&self, name: &str, body: &[u8]) -> HttpAnswer {
        self.req("POST", &self.api_target(name), &[], body)
    }

    /// `tcp_request` with exactly these headers: a request whose `Host` the case chooses.
    pub fn bare(
        &self,
        method: &str,
        target: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> HttpAnswer {
        tcp_request(self.port, method, target, headers, body)
    }

    /// `raw`: `tcp_connect(p)`.
    pub fn raw(&self) -> Raw {
        Raw {
            stream: tcp_connect(self.port),
        }
    }

    /// `head(method, target, extra)`: `extra` is zero or more header lines, each with its
    /// `\r\n`.
    pub fn head(&self, method: &str, target: &str, extra: &str) -> Vec<u8> {
        format!(
            "{method} {target} HTTP/1.1\r\nHost: {}\r\n{extra}\r\n",
            self.h
        )
        .into_bytes()
    }

    /// `wait_request`: a whole request of `daemon_status` with the body `wait`.
    pub fn wait_request(&self) -> Vec<u8> {
        let mut bytes = self.head(
            "POST",
            &self.api_target("daemon_status"),
            "Content-Length: 4\r\n",
        );
        bytes.extend_from_slice(b"wait");
        bytes
    }
}

/// `sb` and `ui` of case `n`, with nothing at the socket.
pub fn alone(n: usize) -> (Sandbox, Ui) {
    let sb = Sandbox::new();
    let ui = Ui::start(&sb, n);
    (sb, ui)
}

/// `sb`, `daemon` and `ui` of case `n`. The bindings are dropped in the reverse order: `ui`
/// and the daemon are told to stop before the folder of the socket goes.
pub fn with_daemon(n: usize) -> (Sandbox, Script, Served, Ui) {
    with_daemon_and(n, UiLimits::default())
}

/// The same with other limits of `ui`.
pub fn with_daemon_and(n: usize, limits: UiLimits) -> (Sandbox, Script, Served, Ui) {
    let sb = Sandbox::new();
    let (script, daemon) = daemon(&sb);
    let ui = Ui::start_with(&sb, n, limits);
    (sb, script, daemon, ui)
}

/// `sb`, `upstream` and `ui` of case `n`.
pub fn with_upstream(n: usize) -> (Sandbox, Upstream, Ui) {
    with_upstream_and(n, UiLimits::default())
}

/// The same with other limits of `ui`.
pub fn with_upstream_and(n: usize, limits: UiLimits) -> (Sandbox, Upstream, Ui) {
    let sb = Sandbox::new();
    let upstream = Upstream::bind(&sb);
    let ui = Ui::start_with(&sb, n, limits);
    (sb, upstream, ui)
}

// ---------------------------------------------------------------------------------------
// Answers
// ---------------------------------------------------------------------------------------

/// A body as text, for a message.
pub fn shown(body: &[u8]) -> String {
    let end = body.len().min(600);
    String::from_utf8_lossy(&body[..end]).into_owned()
}

/// The status and the headers of an answer and the start of its body, for a message.
pub fn described(a: &HttpAnswer) -> String {
    format!(
        "{} {:?} with a body of {} bytes: {:?}",
        a.status,
        a.headers,
        a.body.len(),
        shown(&a.body)
    )
}

/// The values of every header of the answer with this name, given in lower case.
pub fn values<'a>(a: &'a HttpAnswer, name: &str) -> Vec<&'a str> {
    a.headers
        .iter()
        .filter(|(header, _)| header == name)
        .map(|(_, value)| value.as_str())
        .collect()
}

/// `plain(a, status, text)`: the status, the `content-type` `text/plain; charset=utf-8`, and
/// the body that is the bytes of `text` with its line feed.
#[track_caller]
pub fn plain(a: &HttpAnswer, status: u16, text: &str) {
    let body = format!("{text}\n");
    assert_eq!((a.status, shown(&a.body)), (status, shown(body.as_bytes())));
    assert_eq!(a.body, body.as_bytes());
    assert_eq!(a.header("content-type"), Some(PLAIN), "{}", described(a));
}

/// `refused(a, text)`: `plain(a, 403, text)`.
#[track_caller]
pub fn refused(a: &HttpAnswer, text: &str) {
    plain(a, 403, text);
}

/// `fixed(a)`: exactly one header of each of the four names of H1, with the value of H1; a
/// `content-length` that is the length of the body; the `connection` `close`; and none of the
/// headers that no answer has.
#[track_caller]
pub fn fixed(a: &HttpAnswer) {
    fixed_with(a, a.body.len());
}

/// `fixed(a)` for an answer to `HEAD`: no body, and the `content-length` that the case names.
#[track_caller]
pub fn fixed_head(a: &HttpAnswer, length: usize) {
    assert!(a.body.is_empty(), "{}", described(a));
    fixed_with(a, length);
}

#[track_caller]
fn fixed_with(a: &HttpAnswer, length: usize) {
    for (name, value) in H1 {
        assert_eq!(values(a, name), [value], "{name} of {}", described(a));
    }
    assert_eq!(
        values(a, "content-length"),
        [length.to_string()],
        "{}",
        described(a)
    );
    assert_eq!(a.header("connection"), Some("close"), "{}", described(a));
    for name in NEVER {
        assert_eq!(a.header(name), None, "{name} of {}", described(a));
    }
    let cors: Vec<&str> = a
        .headers
        .iter()
        .map(|(name, _)| name.as_str())
        .filter(|name| name.starts_with("access-control-"))
        .collect();
    assert!(cors.is_empty(), "{cors:?} of {}", described(a));
}

/// “One and the same answer”: the same status, the same headers with the same values in the
/// same order, and the same body.
#[track_caller]
pub fn same_answer(a: &HttpAnswer, b: &HttpAnswer) {
    assert_eq!(
        (a.status, &a.headers, &a.body),
        (b.status, &b.headers, &b.body),
        "{} is not the answer {}",
        described(a),
        described(b)
    );
}

/// `err(code, message)` of the test cases: a status and a body.
pub fn err(code: ErrorCode, message: &str) -> (u16, Vec<u8>) {
    encode_error(&ApiError::new(code, message))
}

/// `route_err(method, target)` of the test cases.
pub fn route_err(method: &str, target: &str) -> (u16, Vec<u8>) {
    encode_error(&route(method, target).unwrap_err())
}

/// The `forbidden` answer of F3 for the command with this name.
pub fn read_only_err(name: &str) -> (u16, Vec<u8>) {
    err(
        ErrorCode::Forbidden,
        &format!("the dashboard is read-only: it does not call {name}"),
    )
}

/// “`a` is `expected`”, for `err(…)` and `route_err(…)`: the status and the body of the
/// answer are that pair, and its `content-type` is `application/json`.
#[track_caller]
pub fn assert_is(a: &HttpAnswer, expected: &(u16, Vec<u8>)) {
    assert_eq!((a.status, shown(&a.body)), (expected.0, shown(&expected.1)));
    assert_eq!(a.body, expected.1);
    assert_eq!(a.header("content-type"), Some(JSON), "{}", described(a));
}

/// “`a` is 200 with `{}`”: what the script answers by default.
#[track_caller]
pub fn assert_ok_empty(a: &HttpAnswer) {
    assert_eq!((a.status, shown(&a.body)), (200, "{}".to_owned()));
}

/// “`a` is 200 with the bytes of `INDEX`”.
#[track_caller]
pub fn assert_index(a: &HttpAnswer) {
    assert_page(a, index());
}

/// “`a` is 200 with the bytes of this file”.
#[track_caller]
pub fn assert_page(a: &HttpAnswer, file: &PageFile) {
    assert_eq!(a.status, 200, "{} for {}", described(a), file.path);
    assert!(
        a.body == file.bytes,
        "the answer for {} has {} bytes, which are not the {} bytes of the file: {}",
        file.path,
        a.body.len(),
        file.bytes.len(),
        described(a)
    );
}

/// An `unavailable` answer of F8: the status 503, a body that reads as an `ErrorBody` with
/// the code `unavailable`, and a message of at most 512 characters that starts with `start`.
#[track_caller]
pub fn assert_unavailable(a: &HttpAnswer, start: &str) {
    assert_eq!(a.status, 503, "{}", described(a));
    let body: ErrorBody = match serde_json::from_slice(&a.body) {
        Ok(body) => body,
        Err(error) => panic!("{} is no error body: {error}", described(a)),
    };
    assert_eq!(body.error.code, ErrorCode::Unavailable, "{}", described(a));
    let message = &body.error.message;
    assert!(message.chars().count() <= MAX_MESSAGE_CHARS, "{message:?}");
    assert!(
        message.starts_with(start),
        "{message:?} does not start with {start:?}"
    );
}

/// The start of the `unavailable` message for a socket without a daemon (5.2).
pub fn cannot_connect(sb: &Sandbox) -> String {
    format!("cannot connect to the daemon on the socket {}: ", sock(sb))
}

/// The start of the `unavailable` message for a daemon that did not answer (5.2).
pub fn did_not_answer(sb: &Sandbox, name: &str) -> String {
    format!(
        "the daemon on the socket {} did not answer the request /v1/{name}",
        sock(sb)
    )
}

// ---------------------------------------------------------------------------------------
// `raw`: a connection of the test
// ---------------------------------------------------------------------------------------

/// `raw` of the test cases: `tcp_connect(p)`, a blocking connection to `127.0.0.1` with a
/// read timeout and a write timeout of `WATCHDOG`.
pub struct Raw {
    stream: TcpStream,
}

impl Raw {
    /// `raw.send(bytes)`: writes the bytes with one `write_all` and ignores an error of the
    /// write: whether the peer takes the bytes is its business.
    pub fn send(&mut self, bytes: &[u8]) {
        let _ = self.stream.write_all(bytes);
    }

    /// Closes the sending side. An error is ignored, as in `send`.
    pub fn close_sending(&self) {
        let _ = self.stream.shutdown(Shutdown::Write);
    }

    /// `raw.rest()`: reads until the connection ends or a read fails with an error that is
    /// not the timeout, and returns the bytes read. A timeout fails the test.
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

/// “`raw.rest()` is one answer”: the bytes are exactly one HTTP/1.1 answer: a status line,
/// headers, an empty line, and a body of as many bytes as `content-length` says, with
/// nothing after it.
#[track_caller]
pub fn one_answer(bytes: &[u8]) -> HttpAnswer {
    let (version, answer) = one_answer_of_a_version(bytes);
    assert_eq!(version, "HTTP/1.1", "{:?}", shown(bytes));
    answer
}

/// The same for an answer whose status line starts with `HTTP/1.0` or `HTTP/1.1`; returns
/// which.
#[track_caller]
pub fn one_answer_of_a_version(bytes: &[u8]) -> (String, HttpAnswer) {
    let Some(head) = answer_head(bytes) else {
        panic!(
            "{} bytes that are not one HTTP/1 answer: {:?}",
            bytes.len(),
            shown(bytes)
        );
    };
    let length = head
        .headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse::<usize>().ok());
    let Some(length) = length else {
        panic!("the answer has no content-length: {:?}", shown(bytes));
    };
    let body = &bytes[head.len..];
    assert_eq!(
        body.len(),
        length,
        "the body of one answer has as many bytes as its content-length says, and nothing follows it: {:?}",
        shown(bytes)
    );
    (
        head.version,
        HttpAnswer {
            status: head.status,
            headers: head.headers,
            body: body.to_vec(),
        },
    )
}

/// “The port is gone”: a connection to `127.0.0.1:<p>` is refused; or it succeeds, because
/// another program has bound the port since, and `GET /<S>/` on that connection is not
/// answered with the status 200.
///
/// That nothing answers is never concluded from a wait: a connection that is accepted and
/// then neither answered nor closed fails the test.
#[track_caller]
pub fn assert_port_gone(port: u16, s: &str) {
    let mut stream = match TcpStream::connect((Ipv4Addr::LOCALHOST, port)) {
        Err(error) if error.kind() == ErrorKind::ConnectionRefused => return,
        Err(error) => {
            panic!("the connection to 127.0.0.1:{port} failed, and not as refused: {error}")
        }
        Ok(stream) => stream,
    };
    stream.set_read_timeout(Some(WATCHDOG)).unwrap();
    stream.set_write_timeout(Some(WATCHDOG)).unwrap();
    let request = format!("GET /{s}/ HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");
    let _ = stream.write_all(request.as_bytes());

    // The status line of an answer has its status in the bytes 9 to 11.
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 512];
    while bytes.len() < 12 {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => bytes.extend_from_slice(&chunk[..count]),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => {
                let timed_out = matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut);
                assert!(
                    !timed_out,
                    "something still accepts connections on 127.0.0.1:{port} and neither answers nor closes them: {error}"
                );
                break;
            }
        }
    }
    let is_200 = bytes.len() >= 12 && bytes.starts_with(b"HTTP/1.") && &bytes[8..12] == b" 200";
    assert!(
        !is_200,
        "the port {port} still serves the pages of a stopped `ui`: {:?}",
        shown(&bytes)
    );
}

// ---------------------------------------------------------------------------------------
// `Script` and `daemon`: the stand-in for the daemon, served by `pero_api::server`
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
/// returns `(200, b"{}")`; `big` returns `(200, body)` with `BIG_BYTES` bytes `x`; `big16`
/// the same with `BIG16_BYTES` bytes; `status <n>` returns `(n, b"xyz")`; anything else
/// returns `(200, b"{}")`.
#[derive(Clone, Default)]
pub struct Script {
    state: Arc<Mutex<ScriptState>>,
}

impl Script {
    /// Lets every call with the body `wait` return, those that wait and those that come.
    pub fn open(&self) {
        let waiting = {
            let mut state = lock(&self.state);
            state.open = true;
            std::mem::take(&mut state.waiting)
        };
        for waker in waiting {
            waker.wake();
        }
    }

    /// `started`: the number of calls that have started.
    pub fn started(&self) -> usize {
        lock(&self.state).started
    }

    /// `finished`: the number of calls that returned.
    pub fn finished(&self) -> usize {
        lock(&self.state).finished
    }

    /// `in_flight`: the number of calls that have started and neither returned nor been
    /// dropped.
    pub fn in_flight(&self) -> usize {
        let state = lock(&self.state);
        state.started - state.finished - state.dropped
    }

    /// Every call so far, in the order in which the calls started.
    pub fn record(&self) -> Vec<Call> {
        lock(&self.state).record.clone()
    }

    /// Completes once the test has called `open`.
    async fn opened(&self) {
        poll_fn(|context| {
            let mut state = lock(&self.state);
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
/// future of a call that the server dropped.
struct Running<'a> {
    script: &'a Script,
    returned: bool,
}

impl Running<'_> {
    fn returned(&mut self) {
        self.returned = true;
        lock(&self.script.state).finished += 1;
    }
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        if !self.returned {
            lock(&self.script.state).dropped += 1;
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
            let mut state = lock(&self.state);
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
            (b"big16", _) => (200, vec![b'x'; BIG16_BYTES]),
            (_, Some(status)) => (status, b"xyz".to_vec()),
            _ => (200, b"{}".to_vec()),
        };

        running.returned();
        answer
    }
}

/// `daemon` of the test cases: a new script, served by `pero_api::server` on the socket of
/// the sandbox with `SocketAccess::Owner` and `Limits::default()`. Its clock is its own and
/// is never moved, so the clock of a `ui` counts the sleeps of that `ui` alone.
pub fn daemon(sb: &Sandbox) -> (Script, Served) {
    let script = Script::default();
    let served = {
        let script = script.clone();
        Served::start(
            sb.socket(),
            SocketAccess::Owner,
            ManualClock::new(t0()),
            Limits::default(),
            move || script,
        )
    };
    (script, served)
}

// ---------------------------------------------------------------------------------------
// `upstream`: a listener of the test in place of the daemon
// ---------------------------------------------------------------------------------------

/// `upstream` of the test cases: a `UnixListener` of the test, bound at the socket of the
/// sandbox and set to non-blocking, in place of `daemon`.
pub struct Upstream {
    listener: UnixListener,
}

impl Upstream {
    pub fn bind(sb: &Sandbox) -> Upstream {
        let listener = match UnixListener::bind(sb.socket()) {
            Ok(listener) => listener,
            Err(error) => panic!("cannot bind the socket {}: {error}", sock(sb)),
        };
        listener.set_nonblocking(true).unwrap();
        Upstream { listener }
    }

    /// One `accept` that does not block.
    fn accept(&self) -> Option<UnixStream> {
        match self.listener.accept() {
            Ok((stream, _)) => Some(stream),
            Err(error)
                if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) =>
            {
                None
            }
            Err(error) => panic!("cannot accept a connection of the socket of the test: {error}"),
        }
    }

    /// `upstream.take()`: waits with `wait_for` for one connection and gives it as a blocking
    /// stream with the timeouts of `WATCHDOG`.
    #[track_caller]
    pub fn take(&self) -> UpConn {
        let stream = wait_for("a connection of `ui` to the socket", || self.accept());
        // On macOS a connection inherits the mode of its listener.
        stream.set_nonblocking(false).unwrap();
        stream.set_read_timeout(Some(WATCHDOG)).unwrap();
        stream.set_write_timeout(Some(WATCHDOG)).unwrap();
        UpConn {
            stream,
            received: Vec::new(),
        }
    }

    /// `upstream.idle()`: one `accept` gives “would block”, so no connection waits at the
    /// socket.
    #[track_caller]
    pub fn assert_idle(&self) {
        assert!(
            self.accept().is_none(),
            "a connection waits at the socket of the test"
        );
    }
}

/// One request that a connection of `upstream` received.
pub struct UpRequest {
    /// The request line, without its line end.
    pub line: String,
    /// The headers in their order, the names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// One connection that `ui` made to `upstream`.
pub struct UpConn {
    stream: UnixStream,
    /// Every byte read from the connection so far.
    received: Vec<u8>,
}

impl UpConn {
    /// One read, appended to `received`. The end of the connection, an error and the timeout
    /// fail the test.
    #[track_caller]
    fn read_some(&mut self, what: &str) {
        let mut chunk = vec![0_u8; 65_536];
        loop {
            match self.stream.read(&mut chunk) {
                Ok(0) => panic!("the connection of `ui` to the socket ended inside {what}"),
                Ok(count) => {
                    self.received.extend_from_slice(&chunk[..count]);
                    return;
                }
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) => panic!("cannot read {what} from the connection of `ui`: {error}"),
            }
        }
    }

    /// `c.read_request()`: reads one request: the head up to the empty line and as many bytes
    /// of body as its `content-length` says.
    #[track_caller]
    pub fn read_request(&mut self) -> UpRequest {
        let head_len = loop {
            let found = self
                .received
                .windows(4)
                .position(|window| window == b"\r\n\r\n");
            if let Some(at) = found {
                break at;
            }
            self.read_some("the head of a request");
        };
        let head = std::str::from_utf8(&self.received[..head_len])
            .unwrap()
            .to_owned();
        let mut lines = head.split("\r\n");
        let line = lines.next().unwrap_or_default().to_owned();
        let mut headers = Vec::new();
        for header in lines {
            let Some((name, value)) = header.split_once(':') else {
                panic!("{header:?} is no header of a request");
            };
            headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
        }
        let length = headers
            .iter()
            .find(|(name, _)| name == "content-length")
            .map_or(0, |(_, value)| value.parse::<usize>().unwrap());
        while self.received.len() < head_len + 4 + length {
            self.read_some("the body of a request");
        }
        UpRequest {
            line,
            headers,
            body: self.received[head_len + 4..head_len + 4 + length].to_vec(),
        }
    }

    /// Every byte that the connection has received so far.
    pub fn received(&self) -> &[u8] {
        &self.received
    }

    /// Writes the bytes. `ui` waits for an answer at this moment, so a failure of the write
    /// fails the test.
    #[track_caller]
    pub fn write(&mut self, bytes: &[u8]) {
        if let Err(error) = self.stream.write_all(bytes) {
            panic!("cannot write to the connection of `ui`: {error}");
        }
    }

    /// `c.closed()`: one read that does not block. The end of the connection or an error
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
            Ok(_) => panic!("a byte came on a connection whose request was read whole"),
            Err(error)
                if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) =>
            {
                None
            }
            Err(_) => Some(()),
        }
    }
}

/// Whether the bytes hold the text.
pub fn holds(bytes: &[u8], text: &str) -> bool {
    bytes
        .windows(text.len())
        .any(|window| window == text.as_bytes())
}

// ---------------------------------------------------------------------------------------
// `logs`
// ---------------------------------------------------------------------------------------

/// Whether `logs` holds a record of this level with exactly this text.
pub fn logged(level: log::Level, text: &str) -> bool {
    crate::logs()
        .iter()
        .any(|(found, record)| *found == level && record == text)
}
