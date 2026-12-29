//! One connection and its one request: the order of the checks, the body, the two time
//! limits and the answer (150, statements Q1 to Q7, M1 to M5, R1 to R4, N1 to N5 and T1 to
//! T5).

use std::cell::RefCell;
use std::future::{Future, poll_fn};
use std::pin::pin;
use std::rc::Rc;
use std::task::Poll;

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::header::{ALLOW, CONTENT_LENGTH, CONTENT_TYPE, HeaderValue};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use pero_contracts::api::{
    API_METHOD, ApiError, Caller, CommandInfo, ErrorCode, MAX_REQUEST_BYTES, encode_error, route,
};
use pero_contracts::{Sleep, Timestamp};
use tokio::net::UnixStream;

use super::serving::{Shared, Slot};
use super::{Dispatch, MAX_HEAD_BYTES};

/// The `Content-Type` of every answer.
const JSON: HeaderValue = HeaderValue::from_static("application/json");

/// What the task of a connection and the answering of its request share.
struct Conn<D> {
    shared: Rc<Shared>,
    dispatch: Rc<D>,
    /// The caller of the request; `None` when the credentials of the peer could not be read.
    caller: Option<Caller>,
    slot: Slot,
    /// The one sleep that the connection holds, if it holds one (T5): until its request is
    /// whole the sleep of the request, and from the moment its answer is ready the sleep of
    /// the answer. While `dispatch` runs there is none.
    limit: RefCell<Option<Sleep>>,
}

/// Serves one connection: one request, its answer, and the end of the connection.
/// `accepted` is the time at which the connection was accepted.
pub(super) async fn connection<D: Dispatch + 'static>(
    stream: UnixStream,
    caller: Option<Caller>,
    accepted: Timestamp,
    shared: Rc<Shared>,
    dispatch: Rc<D>,
    slot: Slot,
) {
    let request_limit = shared
        .clock
        .sleep_until(accepted.saturating_add(shared.limits.request_timeout));
    let conn = Rc::new(Conn {
        shared,
        dispatch,
        caller,
        slot,
        limit: RefCell::new(Some(request_limit)),
    });
    let service = service_fn(|request: Request<Incoming>| {
        let conn = Rc::clone(&conn);
        async move { respond(&conn, request).await }
    });
    // One request, then the connection is closed. A client may close its sending side after
    // its request and still gets the answer. No timer is given and the `Date` header is off:
    // `hyper` would take both from the system clock.
    let served = http1::Builder::new()
        .keep_alive(false)
        .half_close(true)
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
        match conn.limit.borrow_mut().as_mut() {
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
enum Body {
    /// The whole body, of at most `MAX_REQUEST_BYTES` bytes. Empty when it is not kept.
    Whole(Vec<u8>),
    /// The body has more than `MAX_REQUEST_BYTES` bytes; the rest was not read.
    TooLong,
}

/// Reads the body to its end, or until more than `MAX_REQUEST_BYTES` bytes of it are read.
/// With `keep` false the bytes are dropped as they are read.
async fn read_body(mut body: Incoming, keep: bool) -> Result<Body, hyper::Error> {
    let mut kept = Vec::new();
    let mut total = 0usize;
    while let Some(frame) = body.frame().await {
        if let Ok(data) = frame?.into_data() {
            total = total.saturating_add(data.len());
            if total > MAX_REQUEST_BYTES {
                return Ok(Body::TooLong);
            }
            if keep {
                kept.extend_from_slice(&data);
            }
        }
    }
    Ok(Body::Whole(kept))
}

/// Answers the request of a connection. Whatever the answer is, the body is read first; a
/// body that is cut or broken is no request and ends the connection without an answer.
async fn respond<D: Dispatch + 'static>(
    conn: &Conn<D>,
    request: Request<Incoming>,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    // The method and the target as the request line has them: nothing is decoded, and a
    // query is part of the target. A fragment was dropped by the parser.
    let method = request.method().as_str().to_owned();
    let target = request.uri().to_string();
    let routed = route(&method, &target);

    let keep = routed.is_ok() && conn.caller.is_some();
    let body = read_body(request.into_body(), keep).await?;

    // The request is whole: its sleep is dropped before anything is dispatched (T2).
    conn.limit.replace(None);

    let response = decide(conn, routed, body).await;

    // The answer is ready: the client has the answer time to take it (T4).
    let clock = &conn.shared.clock;
    let ready = clock.now();
    let answer_limit = clock.sleep_until(ready.saturating_add(conn.shared.limits.answer_timeout));
    conn.limit.replace(Some(answer_limit));
    Ok(response)
}

/// The answer to a request that is whole. The failures decide in this order: the route, the
/// caller, the body, the stop, the dispatch.
async fn decide<D: Dispatch + 'static>(
    conn: &Conn<D>,
    routed: Result<&'static CommandInfo, ApiError>,
    body: Body,
) -> Response<Full<Bytes>> {
    let command = match routed {
        Ok(command) => command,
        Err(error) => return error_response(&error),
    };
    let Some(caller) = conn.caller.clone() else {
        return error_response(&ApiError::new(
            ErrorCode::Unauthenticated,
            "cannot read the user id of the peer of the connection",
        ));
    };
    let body = match body {
        Body::Whole(body) => body,
        Body::TooLong => {
            return error_response(&ApiError::new(
                ErrorCode::TooLarge,
                format!(
                    "the request of {} has more than {MAX_REQUEST_BYTES} bytes",
                    command.name
                ),
            ));
        }
    };
    if conn.shared.stopping.get() {
        return error_response(&ApiError::new(
            ErrorCode::Unavailable,
            "the daemon is stopping",
        ));
    }

    let answer =
        conn.shared
            .start_command(Rc::clone(&conn.dispatch), command, caller, body, &conn.slot);
    match answer.await {
        Ok((status, body)) if (200..=599).contains(&status) => response(status, body),
        Ok((status, _)) => internal(format!(
            "the dispatch answered {} with the status {status}, which is not from 200 to 599",
            command.name
        )),
        // The call ended without an answer: it panicked.
        Err(_) => internal(format!(
            "the command {} failed inside the daemon",
            command.name
        )),
    }
}

/// The answer for a fault of the daemon, which is logged.
fn internal(message: String) -> Response<Full<Bytes>> {
    log::error!("{message}");
    error_response(&ApiError::new(ErrorCode::Internal, message))
}

/// The answer for an error that the server found itself.
fn error_response(error: &ApiError) -> Response<Full<Bytes>> {
    let (status, body) = encode_error(error);
    let mut response = response(status, body);
    if error.code == ErrorCode::MethodNotAllowed {
        response
            .headers_mut()
            .insert(ALLOW, HeaderValue::from_static(API_METHOD));
    }
    response
}

/// An answer with this status and this body, unchanged, and the two headers of every answer.
/// The status is from 200 to 599; any other is sent as 500.
fn response(status: u16, body: Vec<u8>) -> Response<Full<Bytes>> {
    let status = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let length = HeaderValue::from(body.len());
    let mut response = Response::new(Full::new(Bytes::from(body)));
    *response.status_mut() = status;
    response.headers_mut().insert(CONTENT_TYPE, JSON);
    response.headers_mut().insert(CONTENT_LENGTH, length);
    response
}
