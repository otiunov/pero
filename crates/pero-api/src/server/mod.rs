//! The server on the Unix socket: the socket file, one request, identity, the limits, the
//! stop, and the dispatch of every command to a backend (task 150-api-server).
//!
//! The transport does not know which commands a backend serves: [`serve`] takes a
//! [`Dispatch`], and [`Commands`] is the dispatch of every command of the table to one
//! backend. The server authenticates and authorizes nobody: it reads the user id of the peer
//! of every connection and passes it on as the caller.
//!
//! The rules that the clients and the frozen tests rely on:
//!
//! - A connection carries one request. The server answers it and closes the connection.
//! - The server reads the body of a request, up to the first byte beyond the limit, before it
//!   sends any answer.
//! - A command that was dispatched runs to its end, whatever becomes of its connection. Only
//!   the end of a stop drops it.
//! - No answer has a `Date` header, and `hyper` gets no timer: every time is read from the
//!   clock that [`serve`] is given, and every wait is a sleep of that clock.
//! - Nothing is accepted before [`serve`] is called, and everything runs on the one thread:
//!   a task for each connection and one for each command.

mod commands;
mod connection;
mod serving;
mod socket;

use pero_contracts::Duration;
use pero_contracts::api::{Caller, Command, CommandInfo, Handle, decode_request, encode_response};

pub use commands::{Commands, workflow_schema_response};
pub use serving::serve;
pub use socket::{BindError, Listener};

#[cfg(test)]
pub(crate) use serving::{Source, admits, serve_from};
#[cfg(test)]
pub(crate) use socket::Door;

/// The most connections that are open at one time.
pub const MAX_CONNECTIONS: usize = 64;
/// The most bytes of the head of a request: the request line and the headers.
pub const MAX_HEAD_BYTES: usize = 16_384;
/// How long a connection has for its request, from the moment it is accepted.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a client has to take an answer, from the moment the answer is ready.
pub const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a stop waits for the commands that are in flight.
pub const DRAIN_TIMEOUT: Duration = Duration::from_secs(10);
/// How long the server waits after an error of `accept`, unless a connection ends first.
pub const ACCEPT_PAUSE: Duration = Duration::from_secs(1);

/// Who may connect to the socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SocketAccess {
    /// Only the user of the daemon, and the user id 0: the mode `0600`.
    Owner,
    /// Every user that the folder of the socket lets in: the mode `0666`.
    Everyone,
}

impl SocketAccess {
    /// The mode of the socket file: `0o600` or `0o666`.
    pub const fn mode(self) -> u32 {
        match self {
            SocketAccess::Owner => 0o600,
            SocketAccess::Everyone => 0o666,
        }
    }
}

/// The limits of one `serve`.
///
/// A `Limits` is used as it is given, with one exception: a `max_connections` of 0 is taken
/// as 1. A time limit of zero is a limit that has passed when it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The most connections that are open at one time.
    pub max_connections: usize,
    /// How long a connection has for its request, from the moment it is accepted.
    pub request_timeout: Duration,
    /// How long a client has to take an answer, from the moment the answer is ready.
    pub answer_timeout: Duration,
    /// How long a stop waits for the commands that are in flight.
    pub drain_timeout: Duration,
}

/// `MAX_CONNECTIONS`, `REQUEST_TIMEOUT`, `ANSWER_TIMEOUT` and `DRAIN_TIMEOUT`.
impl Default for Limits {
    fn default() -> Limits {
        Limits {
            max_connections: MAX_CONNECTIONS,
            request_timeout: REQUEST_TIMEOUT,
            answer_timeout: ANSWER_TIMEOUT,
            drain_timeout: DRAIN_TIMEOUT,
        }
    }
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
