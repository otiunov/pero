//! The client of the daemon: HTTP/1 with JSON over the Unix socket.
//!
//! Task 020-skeleton added [`Client`] as small as the end-to-end path needs it. Task 152 owns
//! the growth of this module; tasks 153 (`pero mcp`) and 160 (`pero ui`) use it too, so until
//! task 300 its items are only added to, and none is changed or removed.

use std::path::{Path, PathBuf};

use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper::header::{CONTENT_LENGTH, CONTENT_TYPE, HOST};
use hyper::{Method, Request};
use hyper_util::rt::TokioIo;
use pero_contracts::api::{Command, ResponseError, command_path, decode_response};
use tokio::net::UnixStream;

/// The `Host` header of every request: the socket has no host name.
const HOST_NAME: &str = "pero";
/// The `Content-Type` of every request.
const JSON: &str = "application/json";

/// A client of the daemon on a Unix socket.
#[derive(Debug, Clone)]
pub struct Client {
    socket: PathBuf,
}

impl Client {
    /// A client of the daemon that listens on `socket`. Nothing is opened yet.
    pub fn new(socket: impl Into<PathBuf>) -> Client {
        Client {
            socket: socket.into(),
        }
    }

    /// The path given to `new`.
    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// Sends `POST <target>` with this body and returns the status and the body of the answer.
    ///
    /// Every call opens one new connection. The answer is whole when its header and its body
    /// to the end are read; what the connection does after that does not change the result.
    pub async fn post(&self, target: &str, body: Vec<u8>) -> Result<(u16, Vec<u8>), ClientError> {
        // The request is built first: a target that no request can have opens no connection.
        let request = Request::builder()
            .method(Method::POST)
            .uri(target)
            .header(HOST, HOST_NAME)
            .header(CONTENT_TYPE, JSON)
            .header(CONTENT_LENGTH, body.len())
            .body(Full::new(Bytes::from(body)))
            .map_err(|source| ClientError::Request {
                target: target.to_owned(),
                source,
            })?;

        let stream =
            UnixStream::connect(&self.socket)
                .await
                .map_err(|source| ClientError::Connect {
                    socket: self.socket.clone(),
                    source,
                })?;
        let transport = |source| ClientError::Transport {
            socket: self.socket.clone(),
            target: target.to_owned(),
            source,
        };
        let (mut sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
            .await
            .map_err(transport)?;

        let exchange = async {
            let response = sender.send_request(request).await?;
            let status = response.status().as_u16();
            let body = response.into_body().collect().await?.to_bytes();
            Ok::<_, hyper::Error>((status, body.to_vec()))
        };
        tokio::pin!(exchange);
        tokio::pin!(connection);

        // The connection is driven only until the answer is whole. When it ends first, the
        // exchange still gets what was read; when it failed, its error is the cause.
        let mut connection_error = None;
        let mut connection_ended = false;
        loop {
            tokio::select! {
                biased;
                result = &mut exchange => {
                    return result.map_err(|error| transport(connection_error.unwrap_or(error)));
                }
                result = &mut connection, if !connection_ended => {
                    connection_ended = true;
                    connection_error = result.err();
                }
            }
        }
    }

    /// Calls the command `C`.
    pub async fn call<C: Command>(&self, request: &C) -> Result<C::Response, ClientError> {
        let body = serde_json::to_vec(request).map_err(|source| ClientError::Encode {
            command: C::NAME,
            source,
        })?;
        let (status, body) = self.post(&command_path(C::NAME), body).await?;
        Ok(decode_response::<C>(status, &body)?)
    }

    /// The version that the daemon names in its answer of `daemon_status`, read without the
    /// rest of the answer. `None` when the daemon gives no such answer.
    ///
    /// It sends one request, `POST /v1/daemon_status` with the body `{}`. The version is that
    /// of an answer with the status 200 whose body is an object with a member `version`; no
    /// answer, another status and another body all give `None`. So a client can say that the
    /// daemon is of another build also when it cannot read the rest of what that daemon says
    /// (152-cli, V1).
    pub async fn daemon_version(&self) -> Option<String> {
        let target = command_path(<pero_contracts::api::DaemonStatusRequest as Command>::NAME);
        let (status, body) = self.post(&target, b"{}".to_vec()).await.ok()?;
        if status != 200 {
            return None;
        }
        pero_contracts::api::daemon_version(&body)
    }
}

/// Why a client has no answer.
#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    /// The connection to the socket could not be opened.
    #[error("cannot connect to the daemon on the socket {}", socket.display())]
    Connect {
        /// The path of the socket.
        socket: PathBuf,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
    /// The target is not one that an HTTP request can have. No connection was opened.
    #[error("the request {target:?} cannot be built")]
    Request {
        /// The target as it was given.
        target: String,
        /// Why the request cannot be built.
        #[source]
        source: hyper::http::Error,
    },
    /// The exchange failed before the answer was whole.
    #[error("the daemon on the socket {} did not answer the request {target}", socket.display())]
    Transport {
        /// The path of the socket.
        socket: PathBuf,
        /// The target of the request.
        target: String,
        /// The error of the connection.
        #[source]
        source: hyper::Error,
    },
    /// The request of a command could not be written as JSON.
    #[error("the request of {command} cannot be written as JSON")]
    Encode {
        /// `Command::NAME`.
        command: &'static str,
        /// The error of the JSON writer.
        #[source]
        source: serde_json::Error,
    },
    /// The daemon answered with an error, or its answer does not read.
    #[error(transparent)]
    Response(#[from] ResponseError),
}
