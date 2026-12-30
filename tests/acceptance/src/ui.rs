//! `pero_dashboard::ui` in the test process, and one HTTP request over TCP to the loopback
//! address (task 160-dashboard-ui-command: its specification, section 5.5 and the statements
//! HU1 to HU10).
//!
//! `pero ui` is a library function until the binary gets the command, and a test has to hold
//! its clock, its random bytes and its stop. [`ServedUi`] runs the function on a thread of the
//! test process, with a `ManualClock` that the test keeps a clone of and with a writer whose
//! bytes the test reads.
//!
//! It starts no process and sends no signal, so the rules H11 and H15 of the harness are not
//! touched. It connects only to `127.0.0.1`, written as an address so that no name is looked
//! up, and only to the port it is given; it binds nothing (HU10). Only [`ServedUi::start`],
//! [`ServedUi::stop`] and [`ServedUi::wait_end`] wait, and they wait through [`wait_for`]; a
//! connection has the timeouts of [`WATCHDOG`].

use std::error::Error;
use std::future::poll_fn;
use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Poll, Waker};
use std::thread::JoinHandle;

use pero_api::client::Client;
use pero_contracts::{ManualClock, SharedClock};
use pero_dashboard::{ENTROPY_BYTES, UiArgs, UiLimits};

use crate::http::HttpAnswer;
use crate::wait::{WATCHDOG, wait_for};

/// What a printed link starts with, before the port.
const LINK_START: &str = "http://127.0.0.1:";

/// A lock that a panic of another thread does not take away.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The `shutdown` of one `ui`: a flag that the test thread sets and that the thread of `ui`
/// waits for.
#[derive(Default)]
struct Stop {
    state: Mutex<StopState>,
}

#[derive(Default)]
struct StopState {
    begun: bool,
    /// The waker of the last poll of `begun`, while the flag is not set.
    waker: Option<Waker>,
}

impl Stop {
    /// Sets the flag and wakes the thread of `ui`. From here on `begun` is complete.
    fn begin(&self) {
        let waker = {
            let mut state = lock(&self.state);
            state.begun = true;
            state.waker.take()
        };
        // Outside the lock: the waker belongs to the runtime of the other thread.
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    /// Completes once `begin` was called.
    async fn begun(&self) {
        poll_fn(|context| {
            let mut state = lock(&self.state);
            if state.begun {
                Poll::Ready(())
            } else {
                state.waker = Some(context.waker().clone());
                Poll::Pending
            }
        })
        .await;
    }
}

/// What the thread of `ui` shares with the test thread.
#[derive(Default)]
struct Shared {
    /// Everything that `ui` has written to `out` so far.
    output: Mutex<Vec<u8>>,
    /// What `ui` returned, once it has returned.
    ended: Mutex<Option<Result<(), String>>>,
}

/// The `out` of `ui`: it appends to the buffer that the test thread reads.
struct Out(Arc<Shared>);

impl Write for Out {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        lock(&self.0.output).extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// `pero_dashboard::ui` on a thread of the test process.
pub struct ServedUi {
    stop: Arc<Stop>,
    shared: Arc<Shared>,
    /// The thread of `ui`; `None` only after `stop` or `wait_end` has joined it.
    thread: Option<JoinHandle<()>>,
}

impl ServedUi {
    /// Starts a thread named `served-ui` with a Tokio `LocalRuntime` (current thread, the I/O
    /// driver on, the time driver off) and runs `pero_dashboard::ui` there, with a client of
    /// `socket`, with `UiArgs { port }`, and with this entropy, this clock and these limits
    /// (HU1). Returns when `ui` has written a line feed or has returned, whichever comes
    /// first. Does not panic when `ui` returned an error: `ended` has it.
    ///
    /// The clones of a `ManualClock` share one time: the test keeps one and moves it. A `ui`
    /// that used a timer of Tokio would panic on this runtime, which fails the test.
    pub fn start(
        socket: &Path,
        port: u16,
        entropy: [u8; ENTROPY_BYTES],
        clock: ManualClock,
        limits: UiLimits,
    ) -> ServedUi {
        let stop = Arc::new(Stop::default());
        let shared = Arc::new(Shared::default());

        let spawned = {
            let socket = socket.to_path_buf();
            let stop = Arc::clone(&stop);
            let shared = Arc::clone(&shared);
            std::thread::Builder::new()
                .name("served-ui".to_owned())
                .spawn(move || run(socket, port, entropy, clock, limits, stop, shared))
        };
        let thread = match spawned {
            Ok(thread) => thread,
            Err(error) => panic!("cannot start the thread of `ui`: {error}"),
        };
        let served = ServedUi {
            stop,
            shared,
            thread: Some(thread),
        };

        // The one wait of `start`. When the watchdog ends it, `served` is dropped, which
        // begins the stop of a `ui` that still runs.
        wait_for("`ui` to write its link or to return", || {
            (lock(&served.shared.output).contains(&b'\n') || served.ended().is_some()).then_some(())
        });
        served
    }

    /// Everything written to `out` so far (HU2). Panics when that is not UTF-8.
    pub fn output(&self) -> String {
        let bytes = lock(&self.shared.output).clone();
        match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(error) => panic!("the output of `ui` is not UTF-8: {error}"),
        }
    }

    /// The text before the first line feed of `output` (HU3). Panics when there is none.
    pub fn link(&self) -> String {
        let output = self.output();
        match output.split_once('\n') {
            Some((link, _)) => link.to_owned(),
            None => panic!("the output of `ui` holds no line feed, so no link: {output:?}"),
        }
    }

    /// The number between `http://127.0.0.1:` and the next `/` of `link` (HU3). Panics when
    /// the link has another form.
    pub fn port(&self) -> u16 {
        let link = self.link();
        let port = link
            .strip_prefix(LINK_START)
            .and_then(|rest| rest.split_once('/'))
            .and_then(|(port, _)| port.parse::<u16>().ok());
        match port {
            Some(port) => port,
            None => {
                panic!("the link of `ui` does not have the form {LINK_START}<port>/<key>: {link:?}")
            }
        }
    }

    /// Completes the `shutdown` of `ui` (HU4). Does not wait. A second call does nothing.
    pub fn begin_stop(&self) {
        self.stop.begin();
    }

    /// `None` while `ui` has not returned (HU5). Afterwards `Some(Ok(()))`, or
    /// `Some(Err(text))` with the `Display` text of the `UiError`, followed for each source
    /// by `: ` and its text. Panics when the thread has ended with a panic: `ui` has not
    /// returned then, and no wait for it can end.
    pub fn ended(&self) -> Option<Result<(), String>> {
        // The thread records what `ui` returned before it ends, so the look at the thread
        // comes first: a thread that has ended and recorded nothing has panicked.
        let finished = self.thread.as_ref().is_none_or(JoinHandle::is_finished);
        if let Some(result) = lock(&self.shared.ended).clone() {
            return Some(result);
        }
        if finished {
            panic!("the thread of `ui` has ended with a panic: `ui` did not return");
        }
        None
    }

    /// `begin_stop`, then waits with `wait_for` until `ended` is `Some`, then joins the
    /// thread; returns the result of `ended` (HU6).
    pub fn stop(self) -> Result<(), String> {
        self.begin_stop();
        self.wait_end()
    }

    /// `stop` without `begin_stop` (HU6): for a `ui` that returns by itself.
    pub fn wait_end(mut self) -> Result<(), String> {
        let result = wait_for("`ui` to return", || self.ended());
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            panic!("the thread of `ui` has ended with a panic");
        }
        result
    }
}

/// `begin_stop`, without waiting and without joining (HU7): the thread ends by itself. Never
/// blocks and never panics.
impl Drop for ServedUi {
    fn drop(&mut self) {
        self.stop.begin();
    }
}

/// What the thread of `ui` does (HU1): it builds the runtime, runs `ui` to its end and
/// records what `ui` returned, and nothing else.
fn run(
    socket: PathBuf,
    port: u16,
    entropy: [u8; ENTROPY_BYTES],
    clock: ManualClock,
    limits: UiLimits,
    stop: Arc<Stop>,
    shared: Arc<Shared>,
) {
    // No time driver: every wait of `ui` is a sleep of the clock.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build_local(Default::default());
    let runtime = match runtime {
        Ok(runtime) => runtime,
        // A panic of this thread: `ended` reports it to the test thread.
        Err(error) => panic!("cannot build the runtime of the thread of `ui`: {error}"),
    };

    let client = Client::new(socket);
    let clock: SharedClock = Arc::new(clock);
    let mut out = Out(Arc::clone(&shared));
    let result = runtime.block_on(async {
        // The future owns its part of the flag, so it borrows nothing of this thread.
        let shutdown = async move { stop.begun().await };
        pero_dashboard::ui(
            UiArgs { port },
            &client,
            clock,
            entropy,
            limits,
            shutdown,
            &mut out,
        )
        .await
    });
    // Recorded as soon as `ui` has returned; the runtime goes after that.
    *lock(&shared.ended) = Some(result.map_err(|error| chain(&error)));
}

/// An error with its causes, joined by `: `.
fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// A connection to `127.0.0.1` and this port, with a read timeout and a write timeout of
/// `WATCHDOG` (HU8). Panics with a message when the connection fails.
pub fn tcp_connect(port: u16) -> TcpStream {
    let stream = match TcpStream::connect((Ipv4Addr::LOCALHOST, port)) {
        Ok(stream) => stream,
        Err(error) => panic!("cannot connect to 127.0.0.1:{port}: {error}"),
    };
    let timeouts = stream
        .set_read_timeout(Some(WATCHDOG))
        .and_then(|()| stream.set_write_timeout(Some(WATCHDOG)));
    if let Err(error) = timeouts {
        panic!("cannot set the timeouts of the connection to 127.0.0.1:{port}: {error}");
    }
    stream
}

/// Sends one HTTP/1.1 request over a new connection of `tcp_connect` and reads until the
/// connection ends (HU9).
///
/// The request is written with one `write_all`, whose error is ignored: the request line,
/// every header of the caller in the caller's order, `Content-Length` with the length of the
/// body, an empty line and the body. No `Host` and no other header is added. The sending side
/// stays open until the connection has ended. The bytes before the first empty line are the
/// head of the answer; every byte after it is the body, whatever `content-length` says.
/// Panics when the read times out and when no whole head came.
pub fn tcp_request(
    port: u16,
    method: &str,
    target: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> HttpAnswer {
    let mut stream = tcp_connect(port);

    // The whole request in one buffer and one write.
    let mut request = format!("{method} {target} HTTP/1.1\r\n").into_bytes();
    for (name, value) in headers {
        request.extend_from_slice(format!("{name}: {value}\r\n").as_bytes());
    }
    request.extend_from_slice(format!("Content-Length: {}\r\n\r\n", body.len()).as_bytes());
    request.extend_from_slice(body);
    // An error of the write is ignored: whether the exchange worked is decided by the answer
    // alone. A peer that answers before it has read the request makes this write fail.
    let _ = stream.write_all(&request);

    let bytes = read_to_end(
        &mut stream,
        &format!("{method} {target} on 127.0.0.1:{port}"),
    );
    match parse_answer(&bytes) {
        Ok(answer) => answer,
        Err(failure) => panic!(
            "the request {method} {target} on 127.0.0.1:{port} got {} bytes that are no answer: {failure}: {:?}",
            bytes.len(),
            String::from_utf8_lossy(&bytes[..bytes.len().min(600)])
        ),
    }
}

/// Reads until the connection ends or a read fails with an error that is not the timeout,
/// and returns the bytes read. Panics when a read times out.
fn read_to_end(stream: &mut TcpStream, what: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut chunk = vec![0_u8; 65_536];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return bytes,
            Ok(count) => bytes.extend_from_slice(&chunk[..count]),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                panic!(
                    "the connection of {what} was kept open after {} bytes: {error}",
                    bytes.len()
                );
            }
            // A connection that the peer closed with unread bytes ends with an error after
            // the bytes that were sent.
            Err(_) => return bytes,
        }
    }
}

/// The bytes as one answer: a head that ends with an empty line, and a body of every byte
/// after it.
fn parse_answer(bytes: &[u8]) -> Result<HttpAnswer, String> {
    let head_len = bytes
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| "no whole head came".to_owned())?;
    let head = std::str::from_utf8(&bytes[..head_len])
        .map_err(|_| "the head of the answer is not valid UTF-8".to_owned())?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().unwrap_or_default();
    let status = status_line
        .strip_prefix("HTTP/1.1 ")
        .and_then(|rest| rest.get(..3))
        .filter(|code| code.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| format!("{status_line:?} is not the status line of an HTTP/1.1 answer"))?;
    let mut headers = Vec::new();
    for line in lines {
        let (name, value) = line
            .split_once(':')
            .ok_or_else(|| format!("{line:?} is not a header of an HTTP/1.1 answer"))?;
        headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
    }
    Ok(HttpAnswer {
        status,
        headers,
        body: bytes[head_len + 4..].to_vec(),
    })
}
