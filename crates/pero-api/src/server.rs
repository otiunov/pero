//! The server on the Unix socket: the listener, one request, and the dispatch to a backend.
//!
//! Task 020-skeleton added the transport as small as the end-to-end path needs it. The
//! transport does not know which commands a backend serves: [`serve`] takes a [`Dispatch`].
//! Task 150 owns the growth of this module: a stale socket file, graceful shutdown, the
//! permissions of the socket for several users and the `Dispatch` with every command.
//!
//! Three rules hold from here on, because the clients and the frozen tests rely on them. The
//! server reads the body of a request, up to the first byte beyond the limit, before it sends
//! any answer. No answer has a `Date` header, and `hyper` gets no timer, so nothing here reads
//! the system time. And nothing is accepted before [`serve`] is called.

use std::future::Future;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper::header::{ALLOW, CONTENT_LENGTH, CONTENT_TYPE, HeaderValue};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use pero_contracts::api::{
    API_METHOD, ApiError, Caller, Command, CommandInfo, ErrorCode, Handle, MAX_REQUEST_BYTES,
    decode_request, encode_error, encode_response, route,
};
use tokio::net::{UnixListener, UnixStream};
use tokio::task::JoinSet;

/// The mode of the socket file: only the user of the daemon may connect.
const SOCKET_MODE: u32 = 0o600;
/// The `Content-Type` of every answer.
const JSON: HeaderValue = HeaderValue::from_static("application/json");

/// A Unix socket the daemon listens on.
#[derive(Debug)]
pub struct Listener {
    socket: PathBuf,
    inner: UnixListener,
}

impl Listener {
    /// Creates the socket file at `socket` and listens on it. Called on the runtime.
    ///
    /// The socket file gets the mode `0600`. A path that exists, whatever it is, is an error
    /// and is left as it was.
    pub fn bind(socket: impl Into<PathBuf>) -> Result<Listener, BindError> {
        let socket = socket.into();
        let inner = match UnixListener::bind(&socket) {
            Ok(inner) => inner,
            Err(source) => return Err(BindError::Bind { socket, source }),
        };
        let mode = std::fs::Permissions::from_mode(SOCKET_MODE);
        if let Err(source) = std::fs::set_permissions(&socket, mode) {
            remove_socket(&socket);
            return Err(BindError::Permissions { socket, source });
        }
        Ok(Listener { socket, inner })
    }

    /// The path given to `bind`.
    pub fn socket(&self) -> &Path {
        &self.socket
    }
}

/// Why the daemon does not listen on a socket.
#[derive(Debug, thiserror::Error)]
pub enum BindError {
    /// The socket could not be bound, for example because the path exists.
    #[error("cannot listen on the socket {}", socket.display())]
    Bind {
        /// The path of the socket.
        socket: PathBuf,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
    /// The mode of the socket file could not be set. The socket file was removed again.
    #[error("cannot set the permissions of the socket {}", socket.display())]
    Permissions {
        /// The path of the socket.
        socket: PathBuf,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
}

/// Answers the requests that the server has routed.
pub trait Dispatch {
    /// The status and the body of the answer to one request. `command` is the entry that
    /// `pero_contracts::api::route` returned, `caller` the peer of the connection and `body`
    /// the whole body of the request, of at most `MAX_REQUEST_BYTES` bytes.
    async fn dispatch(
        &self,
        command: &'static CommandInfo,
        caller: &Caller,
        body: &[u8],
    ) -> (u16, Vec<u8>);
}

/// What a `Dispatch` does for the command `C`: reads the request, calls the backend and
/// writes the answer (013, statement S4).
pub async fn answer<C, B>(backend: &B, caller: &Caller, body: &[u8]) -> (u16, Vec<u8>)
where
    C: Command,
    B: Handle<C>,
{
    match decode_request::<C>(body) {
        Ok(request) => encode_response::<C>(&backend.handle(caller, request).await),
        Err(error) => encode_response::<C>(&Err(error)),
    }
}

/// Serves the socket until `shutdown` completes.
///
/// When `shutdown` completes, the server stops accepting, removes the socket file and returns
/// `Ok(())`; requests in flight get no answer. When accepting a connection fails, it removes
/// the socket file and returns the error. After the return the path of the socket does not
/// exist.
pub async fn serve<D: Dispatch + 'static>(
    listener: Listener,
    dispatch: Rc<D>,
    shutdown: impl Future<Output = ()>,
) -> Result<(), ServeError> {
    tokio::pin!(shutdown);
    // The connections are tasks of this set, so they end when `serve` returns.
    let mut connections = JoinSet::new();
    let result = loop {
        tokio::select! {
            biased;
            () = &mut shutdown => break Ok(()),
            accepted = listener.inner.accept() => match accepted {
                Ok((stream, _)) => {
                    connections.spawn_local(connection(stream, Rc::clone(&dispatch)));
                }
                Err(source) => {
                    break Err(ServeError::Accept {
                        socket: listener.socket.clone(),
                        source,
                    });
                }
            },
            // Collects the connections that have ended; no rule of the server hangs on it.
            Some(_) = connections.join_next() => {}
        }
    };
    remove_socket(&listener.socket);
    result
}

/// Why the server stopped by itself.
#[derive(Debug, thiserror::Error)]
pub enum ServeError {
    /// Accepting a connection failed. The socket file was removed.
    #[error("cannot accept a connection on the socket {}", socket.display())]
    Accept {
        /// The path of the socket.
        socket: PathBuf,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
}

/// Removes the socket file. A file that is gone already is fine.
fn remove_socket(socket: &Path) {
    if let Err(error) = std::fs::remove_file(socket)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        log::warn!(
            "cannot remove the socket file {}: {error}",
            socket.display()
        );
    }
}

/// Serves one connection: several requests, one after another.
async fn connection<D: Dispatch + 'static>(stream: UnixStream, dispatch: Rc<D>) {
    // The caller is read once per connection.
    let caller = stream
        .peer_cred()
        .ok()
        .map(|peer| Caller::Local { uid: peer.uid() });
    let service = service_fn(move |request: Request<Incoming>| {
        let dispatch = Rc::clone(&dispatch);
        let caller = caller.clone();
        async move { respond(&*dispatch, caller.as_ref(), request).await }
    });
    // No timer is given and the `Date` header is off: `hyper` would take both from the
    // system clock.
    let served = http1::Builder::new()
        .auto_date_header(false)
        .serve_connection(TokioIo::new(stream), service)
        .await;
    if let Err(error) = served {
        // Bytes that are no HTTP request, or a peer that went away: the server goes on.
        log::debug!("a connection ended with an error: {error}");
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

/// Answers one request. The failures decide the answer in this order: the route, the caller,
/// the body, the dispatch. Whatever the answer is, the body is read first.
async fn respond<D: Dispatch>(
    dispatch: &D,
    caller: Option<&Caller>,
    request: Request<Incoming>,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    // The method and the target as the request line has them: nothing is decoded, and a
    // query is part of the target.
    let method = request.method().as_str().to_owned();
    let target = request.uri().to_string();
    let routed = route(&method, &target);

    let body = read_body(request.into_body(), routed.is_ok() && caller.is_some()).await?;

    let command = match routed {
        Ok(command) => command,
        Err(error) => return Ok(error_response(&error)),
    };
    let Some(caller) = caller else {
        return Ok(error_response(&ApiError::new(
            ErrorCode::Unauthenticated,
            "cannot read the user id of the peer of the connection",
        )));
    };
    let body = match body {
        Body::Whole(body) => body,
        Body::TooLong => {
            return Ok(error_response(&ApiError::new(
                ErrorCode::TooLarge,
                format!(
                    "the request of {} has more than {MAX_REQUEST_BYTES} bytes",
                    command.name
                ),
            )));
        }
    };
    let (status, body) = dispatch.dispatch(command, caller, &body).await;
    Ok(response(status, body))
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
fn response(status: u16, body: Vec<u8>) -> Response<Full<Bytes>> {
    let (status, body) = match StatusCode::from_u16(status) {
        Ok(status) => (status, body),
        Err(_) => {
            let (_, body) = encode_error(&ApiError::new(
                ErrorCode::Internal,
                format!("the answer has the status {status}, which is not an HTTP status"),
            ));
            (StatusCode::INTERNAL_SERVER_ERROR, body)
        }
    };
    let length = HeaderValue::from(body.len());
    let mut response = Response::new(Full::new(Bytes::from(body)));
    *response.status_mut() = status;
    response.headers_mut().insert(CONTENT_TYPE, JSON);
    response.headers_mut().insert(CONTENT_LENGTH, length);
    response
}
