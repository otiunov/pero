//! One connection and its one request: the body, the gate, the page or the forward, the two
//! time limits and the answer (specification, B1, G5, P3 to P5, F4 to F8, N1 to N3, N5, N6
//! and T1 to T5).

use std::cell::RefCell;
use std::error::Error;
use std::future::{Future, poll_fn};
use std::pin::pin;
use std::rc::Rc;
use std::task::Poll;

use bytes::Bytes;
use http_body_util::BodyExt;
use hyper::body::{Body, Incoming};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request};
use hyper_util::rt::TokioIo;
use pero_api::client::Client;
use pero_contracts::api::{ApiError, CommandInfo, ErrorCode, MAX_REQUEST_BYTES};
use pero_contracts::{SharedClock, Sleep, Timestamp};
use tokio::net::TcpStream;

use crate::answer::{self, Answer};
use crate::gate::{Plan, Refusal, plan};
use crate::keys::{Entered, Keys, Link};
use crate::serving::{MAX_HEAD_BYTES, Slot, UiLimits};

/// What the connections of one `ui` share.
pub(crate) struct Shared {
    pub(crate) clock: SharedClock,
    pub(crate) limits: UiLimits,
    pub(crate) keys: Keys,
    pub(crate) link: Link,
    /// The client of the daemon. Every forward is one new connection of its own (F5).
    pub(crate) client: Client,
}

/// The one sleep that a connection holds, if it holds one (T5): until its request is whole
/// the sleep of the request, and from the moment its answer is ready the sleep of the
/// answer. While a forward runs there is none.
type Limit = RefCell<Option<Sleep>>;

/// Serves one connection: one request, its answer, and the end of the connection.
/// `accepted` is the time at which the connection was accepted (T1). The connection is open
/// for as long as this future holds its `slot`.
pub(crate) async fn connection(
    stream: TcpStream,
    accepted: Timestamp,
    shared: Rc<Shared>,
    slot: Slot,
) {
    let _slot = slot;
    let request_limit = shared
        .clock
        .sleep_until(accepted.saturating_add(shared.limits.request_timeout));
    let limit: Limit = RefCell::new(Some(request_limit));
    let service = service_fn(|request: Request<Incoming>| respond(&shared, &limit, request));
    // One request, then the connection is closed (N1). A client that closes its sending
    // side before it has the answer ends the connection, and with it a forward that has not
    // returned (N3): that is how `hyper` serves unless told otherwise. No timer is given and
    // the `Date` header is off: `hyper` would take both from the system clock (H4). The
    // connection is served without upgrades, so its protocol never changes (N6).
    let served = http1::Builder::new()
        .keep_alive(false)
        .auto_date_header(false)
        .max_buf_size(MAX_HEAD_BYTES)
        .serve_connection(TokioIo::new(stream), service);
    let mut served = pin!(served);

    // The connection is polled first: when that makes the request whole or the answer ready,
    // the sleep is already the right one when it is looked at.
    let ended = poll_fn(|context| {
        if let Poll::Ready(ended) = served.as_mut().poll(context) {
            return Poll::Ready(Some(ended));
        }
        match limit.borrow_mut().as_mut() {
            Some(limit) => limit.as_mut().poll(context).map(|()| None),
            None => Poll::Pending,
        }
    })
    .await;
    match ended {
        Some(Ok(())) => {}
        // Bytes that are no HTTP request, or a peer that went away: the server goes on.
        Some(Err(error)) => log::debug!("a connection ended with an error: {error}"),
        // Dropping the connection closes it, whatever was read or written.
        None => log::debug!("closed a connection that was beyond its time limit"),
    }
}

/// The body of a request, as far as the server keeps it.
pub(crate) enum Read {
    /// The whole body, of at most `MAX_REQUEST_BYTES` bytes. Empty when it is not kept.
    Whole(Vec<u8>),
    /// The body has more than `MAX_REQUEST_BYTES` bytes; the rest was not read.
    TooLong,
}

/// Reads the body to its end, or until more than `MAX_REQUEST_BYTES` bytes of it are read
/// (B1). With `keep` false the bytes are dropped as they are read (N5).
pub(crate) async fn read_body<B: Body<Data = Bytes>>(
    body: B,
    keep: bool,
) -> Result<Read, B::Error> {
    let mut body = pin!(body);
    let mut kept = Vec::new();
    let mut total = 0_usize;
    while let Some(frame) = body.frame().await {
        if let Ok(data) = frame?.into_data() {
            total = total.saturating_add(data.len());
            if total > MAX_REQUEST_BYTES {
                return Ok(Read::TooLong);
            }
            if keep {
                kept.extend_from_slice(&data);
            }
        }
    }
    Ok(Read::Whole(kept))
}

/// Answers the request of a connection. What the request is follows from its head alone,
/// but whatever the answer is, the body is read first (B1); a body that is cut or broken is
/// no request and ends the connection without an answer (M2). Nothing is spent and nothing
/// is forwarded before the request is whole.
pub(crate) async fn respond<B: Body<Data = Bytes>>(
    shared: &Shared,
    limit: &Limit,
    request: Request<B>,
) -> Result<Answer, B::Error> {
    let (head, body) = request.into_parts();
    let plan = plan(&shared.keys, &head.method, &head.uri, &head.headers);

    // The bytes are kept only of a request that will be forwarded.
    let keep = matches!(plan, Plan::Forward { .. });
    let body = read_body(body, keep).await?;

    // The request is whole: its sleep is dropped before anything is forwarded and before an
    // answer is handed on (T2). A forward holds no sleep (T3).
    limit.replace(None);

    let answer = decide(shared, plan, head.method == Method::GET, body).await;

    // The answer is ready: the client has the answer time to take it (T4).
    let ready = shared.clock.now();
    let answer_limit = shared
        .clock
        .sleep_until(ready.saturating_add(shared.limits.answer_timeout));
    limit.replace(Some(answer_limit));
    Ok(answer)
}

/// The answer to a request that is whole. `get` says whether its method is `GET`.
async fn decide(shared: &Shared, plan: Plan, get: bool, body: Read) -> Answer {
    match plan {
        Plan::Refuse(refusal) => {
            log::debug!("refused a request by the check of its {}", refusal.check());
            answer::refused(refusal)
        }
        // G5. The key is spent here, when the answer of a whole request is decided, whether
        // or not the answer reaches the client.
        Plan::Entry => match shared.link.enter(get) {
            Entered::Redirect => answer::entry(shared.keys.session()),
            Entered::Method => answer::not_get(),
            Entered::Refused { warn } => {
                if let Some(record) = warn {
                    log::warn!("{record}");
                }
                log::debug!(
                    "refused a request by the check of its {}",
                    Refusal::Key.check()
                );
                answer::refused(Refusal::Key)
            }
        },
        // P3: a path that names no file is 404 whatever the method, with no fallback.
        Plan::Page(None) => answer::no_page(),
        Plan::Page(Some(file)) if get => answer::page(file),
        Plan::Page(Some(_)) => answer::not_get(),
        Plan::Fail(error) => answer::api_error(&error),
        Plan::Forward { command, target } => match body {
            // F4.
            Read::TooLong => answer::api_error(&ApiError::new(
                ErrorCode::TooLarge,
                format!(
                    "the request of {} has more than {MAX_REQUEST_BYTES} bytes",
                    command.name
                ),
            )),
            Read::Whole(body) => forward(&shared.client, command, &target, body).await,
        },
    }
}

/// Sends a read-only command to the daemon and gives its answer (F5 to F8). The daemon gets
/// the target and the body, and nothing else of the request of the browser. When this future
/// is dropped, the connection to the socket is closed.
async fn forward(
    client: &Client,
    command: &'static CommandInfo,
    target: &str,
    body: Vec<u8>,
) -> Answer {
    match client.post(target, body).await {
        Ok((status, body)) if (200..=599).contains(&status) => answer::json(status, body),
        Ok((status, _)) => {
            let message = format!(
                "the daemon answered {} with the status {status}, which is not from 200 to 599",
                command.name
            );
            log::warn!("{message}");
            answer::api_error(&ApiError::new(ErrorCode::Internal, message))
        }
        Err(error) => {
            log::debug!("the forward of {} failed", command.name);
            answer::api_error(&ApiError::new(ErrorCode::Unavailable, chain(&error)))
        }
    }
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
