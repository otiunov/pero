# 150-api-server: specification

Design iteration 1. Board line: “HTTP with JSON on the Unix socket, routing, identity on every request, the error format, the stub engine, the workflow and daemon command groups”. Part: API, CLI, MCP, crate `pero-api`. Depends on 020, 014 and 016, all merged.

The design splits the board line (section 10). This task is the server: the socket file, one request, identity, the limits, the stop, and the dispatch with an arm for every command. The stub engine becomes two tasks of its own, 154 and 155.

Names used below. *The server* is `pero_api::server`. *The skeleton backend* is the private `Backend` of the crate `pero` (`crates/pero/src/backend.rs`), which 020 built and 300 removes. *The stub engine* is the in-memory backend of `pero-api` that the clients are built against; it is not part of this task. “013, S2” is statement S2 of the specification of 013; a statement without a task number is one of this specification. 020 numbers its decisions and the statements about its daemon alike, D1 and up, so a reference to one of them says which it is.

## 1. Scope

In scope:

- The socket file: how it is created, its mode, a path that exists, a socket file that a dead daemon left, a second daemon on the same socket, and its removal.
- One request: the order of the checks, the method and the target, the body and its limit, the limit of the head, requests that are not HTTP.
- Identity: the user id of the peer on every request, handed on as `Caller`, and who is admitted at all.
- The answers: the error format and the status of every error code, the headers, the rule for a status that a dispatch may not return.
- The dispatch of all nineteen commands over a `Backend`, `Commands<B>`, and the answer of `workflow_schema`.
- Connections on the one thread: one request per connection, commands that run to their end, the limit on open connections, the time limits for a client that stops sending or reading, what an error of `accept` does.
- The stop: commands in flight are waited for, for a limited time.
- The call sites in the crate `pero`: the skeleton daemon binds, serves and dispatches through the new interface (section 5.4).
- One addition to the acceptance harness: a server in the test process, `Served` (section 5.5).

Out of scope, each with its owner:

- The stub engine for the workflow and the daemon commands, and its model of the reload: 154 and 155 (section 10).
- The run commands of the stub engine: 151. The CLI: 152. `pero mcp`: 153.
- Authentication and authorization: the interfaces and the local-user implementation are 140, the keys of the configuration 133. The server passes the `Caller` on and checks no level (decision D14).
- Reading the socket path from `pero-config`, the order “data root, then socket” of the start, and the real backend: 300.
- A guard against two daemons on one data root: 300, with a question for the person (assumption A4).
- The network port, TLS and tokens: later waves. Nothing is built for them. One request per connection (D5) is a setting of the HTTP server and can be different for a port.

## 2. What exists and what this task does with it

`crates/pero-api/src/` holds `server.rs` (304 lines), `client.rs` (157), `cli.rs` (46), `lib.rs` (12) and `tests.rs` (697), all from 020.

| Item | This task |
| --- | --- |
| `server::Dispatch`, `server::answer` | Kept, unchanged |
| `server::Listener::socket` | Kept |
| `server::Listener::bind` | Replaced: it is an `async fn` and has a second argument, a path that exists is looked at, five new variants of `BindError` (statements F1 to F7). The variants `Bind` and `Permissions` and their messages stay |
| `server::serve` | Replaced: it takes the clock and the limits, returns `()`, waits for commands in flight and survives an error of `accept` (X1, Z1 to Z6) |
| `server::ServeError` | Removed: nothing makes `serve` fail any more |
| The order route, caller, body, dispatch (020, T2 to T5) | Kept; “stopping” is added before the dispatch (Q1) |
| The body is read before any answer (020, T4 and decision D15) | Kept, word for word (Q3) |
| No `Date` header, no timer for `hyper` (020, T6) | Kept (R1) |
| Several requests on one connection (020, T7, first sentence) | Removed: one request per connection (N1) |
| “Requests in flight get no answer”, “an accept error ends `serve`” (020, T8) | Replaced (Z3, X1) |
| A status that is no HTTP status is answered `internal` (code only, no statement) | Replaced by a rule (R3) |
| `client.rs`, `cli.rs` | Not touched: 152 owns them, and until 300 they are only added to (020, decision D2) |
| `lib.rs` | Its doc comment only |
| `tests.rs` | The unit tests of the server are adapted and extended; those of the client and of `pero run` stay |
| New | `SocketAccess`, `Limits`, six constants, `Commands<B>`, `workflow_schema_response` |

In the crate `pero` (the private skeleton, which 300 removes): `daemon.rs`, `backend.rs` and `tests.rs` are adapted (section 5.4). `main.rs`, `engine.rs`, `store.rs`, `settings.rs` and `logger.rs` are not touched.

## 3. Decisions

Each decision names what it follows from. A decision that the concept does not cover is an assumption of section 13 and is recorded in `docs/open-questions.md`.

- **D1. The task is the server; the stub engine is split off.** Section 10 gives the estimate and the two new tasks. Reason: `CLAUDE.md`, “Main session and the board” (a task fits one pull request that a reviewer can read in one session). Assumption A1.
- **D2. The seam of 020 stays.** `serve` takes a `Dispatch`, which returns a status and a body. `Dispatch` and `answer` keep their signatures, because the unit tests of the client answer through a `Dispatch` with bytes that no command gives. What changes, changes together with its call site in `crates/pero/src/` (020, decision D2).
- **D3. One dispatch for every command: `Commands<B: Backend>`.** A `match` on the name of the routed command, one arm per entry of `COMMANDS`, each arm `answer::<C, B>`. Reason: 013, section 11; 020, decision D4. The skeleton daemon uses it from this task on, so the frozen tests reach every arm through the binary (K1, test case 20).
- **D4. The server does not authenticate and does not authorize.** It builds `Caller::Local { uid }` and passes it on. Reason: 013, D7 and S2; `CLAUDE.md`, “Design rules” (identity and permission checks go through the authentication and authorization interfaces, which 140 defines and a backend calls).
- **D5. One request per connection.** The server answers and closes. Reason: no client of the first version uses a connection twice (020, K1); without connections that idle between requests, the limit on connections is a limit on requests in flight, the stop has nothing idle to close, and the identity is read for every request. Assumption A2. This removes the first sentence of 020, T7; no frozen test relies on it.
- **D6. A command that was dispatched is not cancelled by its client.** The call of `dispatch` runs in a task of its own; a connection that ends drops only the answer. Reason: 013, B6: a command that is answered with a success “has recorded its effect in the state before the answer is sent”, and one that is answered with an error other than `internal` “has changed nothing”. A command that is cut at an arbitrary point keeps neither. Probed: with the settings of 020, `hyper` drops the future of a request as soon as its client closes (notes.md). Assumption A13.
- **D7. Time limits come from the clock.** A request must be whole 30 seconds after its connection was accepted, and an answer must be taken 30 seconds after it is ready; a command itself has no limit. Reason: `CLAUDE.md`, “Clock”; 016, section 11 (“the server must not give up on a command after a short time”). `hyper` still gets no timer (020, T6). Assumption A5.
- **D8. At most 64 open connections.** More wait in the queue of the socket. Reason: the lightness budget: the server cannot be made to hold descriptors and buffers without a bound. Assumption A6.
- **D9. An error of `accept` does not end the server.** It waits and tries again. Reason: the usual cause is a process that is out of descriptors for a moment, and a daemon that exits then stops its schedule for an API fault. Assumption A8.
- **D10. The stop waits for commands in flight, for at most 10 seconds.** While it waits, new requests are answered `unavailable`. Reason: D6; a daemon that never stops is the worse fault, so the wait is bounded. This replaces the second sentence of 020, statement D5 of “The daemon” (“it does not wait for a run or a request in flight”) for requests; runs and steps are not touched, as before. Assumption A7.
- **D11. A path that exists is looked at before it is refused.** What is not a socket is refused and left alone. A socket that a process listens on is refused. A socket that nobody listens on is what a dead daemon left: it is removed, and the daemon starts. Reason: the concept, “Daemon supervision” (the supervisor restarts the daemon after a crash); a file that a crash leaves must not keep the daemon down. Assumption A4, with its limit.
- **D12. Two modes of the socket file, and a check of the peer.** `SocketAccess::Owner` is the mode `0600` and admits only the user of the daemon; `SocketAccess::Everyone` is `0666` and leaves the admission to the folder of the socket and to the access rules. With `Owner` the server also compares the user id of every peer, so the moment between `bind` and the change of the mode admits nobody (I4). Reason: the concept, “API and MCP” (“file system permissions control access”); 020, A7 and code review 1, finding 3. Assumption A3.
- **D13. The target of a request is what the HTTP parser gives.** A fragment is dropped by the parser before the server sees the request. Reason: the alternative is a reader of the request line next to `hyper`, for a target that no HTTP client sends. Assumption A9.
- **D14. Before 140 exists, the daemon admits only its own user.** The skeleton backend admits every caller that the socket lets in (020, A7), so the skeleton daemon binds with `SocketAccess::Owner`. `Commands` puts every command through `Handle::handle` of one backend value and adds no check of its own; 300 passes a backend whose every command goes through the one access guard.
- **D15. The answer of `workflow_schema` is built in `pero-api`.** `workflow_schema_response()` is the one place; the skeleton backend serves the command with it now, and the stub engine and 300 use it. Reason: 011, design review 1; 016, D36.
- **D16. The limits are a value, the defaults are constants.** `serve` takes a `Limits`; `Limits::default()` holds the constants. Reason: tests need a small limit and a short wait; no setting is defined, because the concept names none (A6).
- **D17. No new log of requests.** The server logs faults, not requests. The audit record of who started and who changed something is the backend's (the concept, “Access”).

## 4. The notes passed on to 150

| Note | Answer |
| --- | --- |
| 013, design review 1, finding 5: a test that every entry of `COMMANDS` has an arm | Test case 20 (acceptance, through the binary): every command answers a body that is no JSON object with the `bad_request` of its own request type. Test case 60 (unit): with a recording backend, a valid request of every command reaches its own `Handle` and no other. Statement C3 says what a missing arm answers |
| The same finding: what the server does about access before 140 | D4, D14, I3, I4, K1 |
| 011, design review 1: the workflow schema must be served | D15, C5, K2, test cases 21 and 22 |
| 020, code review 1, finding 1: `Uri::to_string()` drops a fragment | D13, Q2, assumption A9, test case 26. The contracts owner may want to word 013, S1 accordingly (section 12) |
| 020, code review 1, finding 2: a status that is no HTTP status has no rule | R3, test case 48 |
| 020, code review 1, finding 3: the mode between `bind` and the change | D12, F3, I4, test case 63 |
| 016, design review 2, finding 7: the version of a workflow that returns after a removal | This task has no stub and fixes no version number. The rule goes to 154 and 155 (section 12) |
| 016, design review 2, finding 2: the kind B cases 174 to 204 | Section 11: none is a test of 150; all 31 go to 155 |
| 110, design review 1, finding 8: an address without a run; one damaged document fails a list | Not answered here: the server reads no state and has no run command. Passed on to 151 with a recommendation (section 12) |
| 130: the data root is created before the socket is bound; unit cases 71 and 82 of 020 | Stays with 300, as the note says. `bind` creates no folder (F1) and does not depend on the order. Case 71 keeps passing: its path is a regular file (F1, step 2) |
| 130: a socket path that ends in `/` | F1, step 1; test case 9 |
| 015 and 013: an answer of a log command is limited in bytes | The server limits a request (Q4, Q5) and no answer (R4, assumption A11). The time limit T4 bounds how long a slow reader holds a connection. 151 keeps the answers of `run_log` bounded |

## 5. Interface

### 5.1 `pero_api::server`

Everything public of the server is in this one module. The developer may spread the code over private submodules.

```rust
use std::future::Future;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use pero_contracts::api::{Backend, Caller, Command, CommandInfo, Handle, WorkflowSchemaResponse};
use pero_contracts::{Duration, SharedClock};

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
    pub const fn mode(self) -> u32;
}

/// A Unix socket the daemon listens on.
#[derive(Debug)]
pub struct Listener { /* private */ }

impl Listener {
    /// Creates the socket file at `socket` and listens on it (F1). Called on the runtime. It
    /// waits for nothing but the answers of the system.
    pub async fn bind(
        socket: impl Into<PathBuf>,
        access: SocketAccess,
    ) -> Result<Listener, BindError>;
    /// The path given to `bind`.
    pub fn socket(&self) -> &Path;
    /// The access given to `bind`.
    pub fn access(&self) -> SocketAccess;
}

/// Why the daemon does not listen on a socket.
#[derive(Debug, thiserror::Error)]
pub enum BindError {
    #[error("cannot listen on the socket {}: a path that ends with a slash names a folder", socket.display())]
    Folder { socket: PathBuf },
    #[error("cannot listen on the socket {}: the path exists and is not a socket", socket.display())]
    NotASocket { socket: PathBuf },
    #[error("cannot listen on the socket {}: another process is listening on it", socket.display())]
    InUse { socket: PathBuf },
    #[error("cannot listen on the socket {}: cannot find out whether a process is listening on it", socket.display())]
    Probe { socket: PathBuf, #[source] source: std::io::Error },
    #[error("cannot listen on the socket {}: cannot remove the socket file that no process is listening on", socket.display())]
    Stale { socket: PathBuf, #[source] source: std::io::Error },
    #[error("cannot listen on the socket {}", socket.display())]
    Bind { socket: PathBuf, #[source] source: std::io::Error },
    #[error("cannot set the permissions of the socket {}", socket.display())]
    Permissions { socket: PathBuf, #[source] source: std::io::Error },
}

/// Answers the requests that the server has routed. Unchanged from 020.
pub trait Dispatch {
    async fn dispatch(
        &self,
        command: &'static CommandInfo,
        caller: &Caller,
        body: &[u8],
    ) -> (u16, Vec<u8>);
}

/// What a `Dispatch` does for the command `C`. Unchanged from 020.
pub async fn answer<C, B>(backend: &B, caller: &Caller, body: &[u8]) -> (u16, Vec<u8>)
where
    C: Command,
    B: Handle<C>;

/// The dispatch of every command of `COMMANDS` to one backend.
#[derive(Debug, Clone)]
pub struct Commands<B> { /* private */ }

impl<B> Commands<B> {
    pub fn new(backend: B) -> Commands<B>;
    /// The backend given to `new`.
    pub fn backend(&self) -> &B;
}

impl<B: Backend> Dispatch for Commands<B> { /* C1 to C4 */ }

/// The answer of `workflow_schema`, the same for every caller (016, D36 and B21).
pub fn workflow_schema_response() -> WorkflowSchemaResponse;

/// The limits of one `serve`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub max_connections: usize,
    pub request_timeout: Duration,
    pub answer_timeout: Duration,
    pub drain_timeout: Duration,
}

/// `MAX_CONNECTIONS`, `REQUEST_TIMEOUT`, `ANSWER_TIMEOUT` and `DRAIN_TIMEOUT`.
impl Default for Limits { /* … */ }

/// Serves the socket until `shutdown` completes and the commands in flight have ended (Z1 to Z6).
pub async fn serve<D: Dispatch + 'static>(
    listener: Listener,
    dispatch: Rc<D>,
    clock: SharedClock,
    limits: Limits,
    shutdown: impl Future<Output = ()>,
);
```

`serve` is called on a `tokio::runtime::LocalRuntime`, or inside a `LocalSet`, with the I/O driver on: it starts its tasks with `spawn_local`. It uses no timer of Tokio itself: every wait is a sleep of `clock`. A clock of `pero-platform` needs the time driver of the runtime that awaits its sleeps, as in the binary; a `ManualClock` needs none.

A `Limits` is used as it is given, with one exception: a `max_connections` of 0 is taken as 1. A time limit of zero is a limit that has passed when it starts.

No exit code is defined here: the task adds no command. `pero daemon` keeps the codes of 020: 0 after a stop, 1 for a start that failed.

### 5.2 Messages

The error of an answer that the server builds itself is `encode_error` of `ApiError::new` with the code and the message of this table. Every other error answer is what `route`, `decode_request` or the backend gave.

| Code | Message | When |
| --- | --- | --- |
| `unauthenticated` | `cannot read the user id of the peer of the connection` | I2. Unchanged from 020 |
| `too_large` | `the request of <name> has more than 1048576 bytes` | Q4. Unchanged from 020 |
| `unavailable` | `the daemon is stopping` | Z2 |
| `internal` | `the dispatch answered <name> with the status <status>, which is not from 200 to 599` | R3 |
| `internal` | `the server has no handler for the command <name>` | C3 |
| `internal` | `the command <name> failed inside the daemon` | N5 |

`<name>` is the name of the routed command.

The status of an error is the one of its code, as 013 fixes it and `ErrorCode::status` returns it: `bad_request` 400, `unauthenticated` 401, `forbidden` 403, `not_found` 404, `unknown_command` 404, `method_not_allowed` 405, `conflict` 409, `too_large` 413, `invalid` 422, `internal` 500, `unavailable` 503. The body is `{"error":{"code":"…","message":"…"}}`. The server defines no code and no status of its own.

### 5.3 Log records

Through the `log` facade. The texts of the first two rows are checked by acceptance tests; the others are read by the code reviewer.

| Level | Text | When |
| --- | --- | --- |
| `info` | `removed the socket file <socket>, which no process was listening on` | F1, step 3 |
| `warn` | `the limit of <n> open connections is reached, further connections wait` | N6 |
| `warn` | `closed a connection of the user id <uid>: the socket <socket> admits only the user of the daemon` | I4 |
| `warn` | `cannot accept a connection on the socket <socket>: <error of the system>` | X1 |
| `warn` | `stopping with the command <name> still running` | Z4, once per command |
| `warn` | `cannot remove the socket file <socket>: <error of the system>` | Z5 |
| `warn` | `left the path <socket> alone: it no longer names the socket file of this daemon` | Z5 |
| `error` | The three `internal` messages of section 5.2 | R3, C3, N5 |
| `debug` | Not fixed | A connection that ended with an error, a connection closed by a time limit |

No record holds a byte of a request or of an answer.

### 5.4 Private to `pero`

Nothing here is an interface between crates. The developer of this task changes three files of the skeleton, which 020, decision D2 allows for a seam that changes with its call site:

- `daemon.rs`: `Listener::bind(&settings.socket, SocketAccess::Owner).await`; `serve(listener, Rc::new(Commands::new(backend)), clock, Limits::default(), shutdown)`; the variant `DaemonError::Serve` goes. The order of the start does not change (K3).
- `backend.rs`: the `impl Dispatch for Backend` goes. `Backend` implements `Handle<C>` for all nineteen request types, so it is a `Backend` of the contracts (K2).
- `tests.rs`: unit case 72 of 020 follows K2.

### 5.5 The harness: `pero_acceptance::Served`

Written by the acceptance test author in a new file `tests/acceptance/src/served.rs`; `lib.rs` gets the two lines that declare and export it (020, section 10). It serves a `Dispatch` of the test in the test process, on a thread of its own, so that a test can hold a command open, move a clock that it owns and stop the server, none of which the binary allows.

```rust
/// A server of `pero_api::server` on a thread of the test process.
pub struct Served { /* private */ }

impl Served {
    /// Starts a thread with a Tokio `LocalRuntime` (current thread, I/O driver on), binds
    /// `socket` there with `access` and serves `make()` with `clock` and `limits`. Returns
    /// when the socket is bound. Panics with the chain of the `BindError` when it is not.
    pub fn start<D, F>(
        socket: &Path,
        access: SocketAccess,
        clock: ManualClock,
        limits: Limits,
        make: F,
    ) -> Served
    where
        D: Dispatch + 'static,
        F: FnOnce() -> D + Send + 'static;

    /// The path of the socket.
    pub fn socket(&self) -> &Path;
    /// Completes the `shutdown` of `serve`. Does not wait. A second call does nothing.
    pub fn begin_stop(&self);
    /// Whether `serve` has returned and the thread has ended.
    pub fn stopped(&self) -> bool;
    /// `begin_stop`, then waits with `wait_for` until `stopped`, then joins the thread.
    pub fn stop(self);
}

/// `begin_stop`, without waiting and without joining.
impl Drop for Served { /* … */ }
```

`ManualClock` is `pero_contracts::ManualClock`; its clones share one time, so the test keeps one and moves it.

## 6. Behaviour

### The socket file

- F1. `Listener::bind(socket, access).await` works in this order and stops at the first failure. It creates nothing but the socket file, and no folder.
  1. A path whose text ends with `/` is `BindError::Folder`. Nothing is asked of the system.
  2. It asks the system once what the path names, without following a link. When nothing is there, it goes on with step 4. A failure other than “not found” is `BindError::Probe`. A path that names anything but a socket, such as a regular file, a folder or a link, whatever the link points to, is `BindError::NotASocket`, and the path is left as it was.
  3. The path names a socket. It connects to it once, and it does not wait when the queue of the socket has no room: on Linux that is the failure “would block” and so `BindError::Probe`. When the connection is made, a process is listening: the connection is closed at once, no byte is sent, the path is left as it was and the result is `BindError::InUse`. When the system refuses the connection (“connection refused”), no process is listening: the file is removed and the record of section 5.3 is logged; a file that is gone by then is fine, and another failure of the removal is `BindError::Stale`. When the path is gone (“not found”), it goes on. Any other failure of the connection is `BindError::Probe`, and the path is left as it was.
  4. It binds a Unix stream socket at the path. A failure of the kind “address in use” is `BindError::InUse`: another process created the path in the meantime. Every other failure is `BindError::Bind` with the error of the system: a folder that does not exist, a path that is too long for a socket, a folder that may not be written.
  5. It sets the mode of the socket file to `access.mode()`. When that fails, it removes the socket file, and the result is `BindError::Permissions`.
  6. It keeps the device and inode numbers of the socket file, for Z5, and the user id of the process, `pero_platform::current_uid()`, for I4.
- F2. `SocketAccess::Owner.mode()` is `0o600` and `SocketAccess::Everyone.mode()` is `0o666`. After a successful `bind` the permission bits of the socket file are exactly these, whatever the mode mask of the process is.
- F3. Between steps 4 and 5 the file has the mode that the mode mask leaves. No connection is accepted before `serve` is called, and with `Owner` statement I4 holds for every connection, whenever it was made. So that moment admits nobody whom the mode would keep out.
- F4. A failure leaves the path as it was, with one exception: when step 3 has removed a file and step 4 then fails, the file is not put back.
- F5. A known limit, assumption A4: steps 2 to 4 are separate calls. Two daemons that start at the same moment over the same file that nobody listens on can both pass step 3; the later one then removes the socket file of the earlier one and binds its own. The earlier daemon keeps running and can no longer be reached. The same happens to a living daemon on macOS whose queue of waiting connections is full, which takes 64 open connections and a full queue behind them: macOS refuses a further connection as it refuses one to a socket that nobody listens on, so a second daemon that is started then takes the socket file for one that a dead daemon left. Nothing in this task detects either; the guard of 300 (section 12) closes both.
- F6. `socket()` is the path as it was given, and `access()` the access.
- F7. A `Listener` that is dropped without `serve` leaves the socket file in place. Its owner removes it, as the skeleton daemon does when its data root cannot be created.

### Identity

- I1. When the server accepts a connection, it asks the system once for the credentials of the peer, before it reads a byte. With a user id `uid`, the caller of the request of that connection is `Caller::Local { uid }`. A connection carries one request (N1), so the identity is taken anew for every request. Nothing that a client sends, no header and no member of a body, names or changes the caller.
- I2. When the credentials cannot be read, a request that `route` accepts is answered with the code `unauthenticated` and the message of section 5.2, and `dispatch` is not called (013, S2).
- I3. The server looks up no user, no group and no level, and calls nothing that can wait for a directory service. It passes the caller to `dispatch`; the backend authenticates and authorizes (013, D7).
- I4. With `SocketAccess::Owner`, a connection whose peer has a user id that is neither the user id kept by `bind` nor 0 is closed at once: no byte is read, no answer is written, and the record of section 5.3 is logged. With `SocketAccess::Everyone` every user id is passed on.
- I5. The credentials are those that the system holds for the connection, which it takes when the connection is made. The server does not ask again.

### One request

- Q1. For the request of a connection the server works in this order and answers with the first failure:
  1. `route(method, target)` (013, S1); an error is answered with `encode_error`.
  2. The caller (I2).
  3. The body (Q3, Q4).
  4. Whether the server is stopping (Z2).
  5. `dispatch(command, &caller, &body)`, called once, with the entry that `route` returned, the caller of I1 and the whole body. Its status and its body are the answer (R3).

  The order is the order in which a failure decides the answer; Q3 says when the answer is sent.
- Q2. The method is the method of the request line, byte for byte: `post` is not `POST`. The target is the request target of the request line up to its first `#`, with nothing decoded: a path with its query, or whatever other form the request line has, such as `http://pero/v1/run_start` or `*`. A target that is no path is passed on as `http::Uri` writes it, which may differ from the request line in a detail, such as a path `/` for an absolute target that has none; no such target is a command. So `/v1/run_start?x=1`, `/v1/run%5Fstart` and `http://pero/v1/run_start` are no commands. A `#` and what follows it never reach the server: the HTTP parser drops them, and `/v1/run_start#x` is served as `/v1/run_start` (assumption A9).
- Q3. Before the server sends any answer of Q1, it reads the body of the request: to its end, or until it has read more than `MAX_REQUEST_BYTES` bytes of it, whichever comes first. It does not answer earlier, also not from a `Content-Length` header that already shows a longer body. It keeps at most `MAX_REQUEST_BYTES` bytes, and bytes that will not be passed on are dropped as they are read. A body may come with a `Content-Length` or chunked. The server looks at no header of a request: not at `Content-Type`, not at `Accept`, not at `Host`. This is 020, T4, kept.
- Q4. A body of more than `MAX_REQUEST_BYTES` bytes is answered with the code `too_large` and the message of section 5.2, and `dispatch` is not called (013, S3). A body of exactly `MAX_REQUEST_BYTES` bytes is passed on whole. Of a longer body the server leaves the rest unread and closes the connection behind the answer.
- Q5. The head of a request, its request line and its headers, has at most `MAX_HEAD_BYTES` bytes and at most 100 headers. A head of up to 8 000 bytes with up to 50 headers is always accepted. A head of more than `MAX_HEAD_BYTES` bytes never reaches `route` (M1).
- Q6. A request with the header `Expect: 100-continue` gets the interim answer `HTTP/1.1 100 Continue`, followed by an empty line, when the server starts to read its body, which is before any answer of Q1.
- Q7. Bytes that follow the request on its connection are not looked at (N1).

### Requests that are not HTTP

- M1. What `hyper` does not read as an HTTP/1 request never reaches `route`, and nothing is dispatched: a request line that is broken, a target without a leading `/` that is no other form of a target, a `Content-Length` that is no number or two that differ, a head beyond the limits of Q5. `hyper` answers such bytes with the status 400, 414 or 431 and an empty body, or closes the connection without an answer. That answer is not in the error format of 013. No client of Pero sends such bytes.
- M2. A body that ends before the length that its head gives, or whose chunks are not chunks, is not a request: the connection is closed without an answer and nothing is dispatched.
- M3. A client may close its sending side once the request is whole; it still gets the answer.
- M4. A connection that is closed without a byte is nothing: the server answers nothing and logs nothing above `debug`. The look of another daemon at the socket (F1, step 3) is such a connection.
- M5. No bytes that a peer sends make the server panic or end `serve` (020, T9, kept).

### Answers

- R1. Every answer of Q1 has the header `Content-Type: application/json` and a `Content-Length` that is the length of its body. An answer with the status 405 that comes from `route` also has `Allow: POST`. The answer to a request with the method `HEAD` has these headers and, as HTTP says, no body. No answer has a `Date` header, and `hyper` gets no timer, so nothing in the server reads the system time (020, T6, kept).
- R2. The server writes one answer on a connection and closes it. The answer to an HTTP/1.1 request says so with the header `Connection: close`.
- R3. A status from 200 to 599 that `dispatch` returns is sent unchanged, with the body unchanged (013, S5). Any other status is not sent: the answer has the code `internal` and the message of section 5.2, and the fault is logged at the level `error`. What becomes of the body with a status that has none by HTTP, 204 and 304, is not fixed: the contracts have no such status.
- R4. The server does not limit the size of an answer. T4 limits how long a client may take to read it.

### Commands

- C1. `Commands<B>::dispatch(command, caller, body)` returns `answer::<C, B>(backend, caller, body)` for the request type `C` whose `C::NAME` is `command.name`. That holds for each of the nineteen entries of `COMMANDS`.
- C2. So for every command: a body that `decode_request::<C>` refuses is answered with that error, and the backend is not called; otherwise `Handle::<C>::handle` of the backend is called once, with the caller unchanged and the request that was read, and the answer is `encode_response::<C>` of its result (013, S4).
- C3. A `CommandInfo` whose name is none of the nineteen is answered with the code `internal` and the message of section 5.2, the backend is not called, and the fault is logged at the level `error`. `route` returns only entries of `COMMANDS`, so this is the answer of a command that a later contracts task adds to the table before `pero-api` has its arm; it is never `unknown_command`.
- C4. `Commands` checks no identity and no level, keeps no state and calls nothing but the backend.
- C5. `workflow_schema_response()` is `WorkflowSchemaResponse { schema: pero_contracts::workflow::workflow_schema() }`.

### Connections

- N1. A connection carries one request. After its answer the server closes the connection.
- N2. Every connection is served by a task of its own on the runtime of `serve`. The server starts no thread. Connections do not wait for each other: while a call of `dispatch` has not returned, other connections are accepted, read, dispatched and answered.
- N3. A call of `dispatch` that has started runs until it returns, whatever becomes of its connection: the client closes it, an error of the system ends it, T4 closes it. Its answer is then dropped. The one exception is the end of a stop (Z4).
- N4. The server does not put commands in an order: `dispatch` is called again while earlier calls have not returned, also for the same command and the same caller.
- N5. A call of `dispatch` that ends with a panic is answered with the code `internal` and the message of section 5.2 and logged at the level `error`; the server goes on.
- N6. A connection is *open* from the moment it is accepted until it has ended and the call of `dispatch` for its request, if there was one, has returned. At most `limits.max_connections` connections are open. While that many are open, the server accepts none: further connections wait in the queue of the socket, and the server accepts again when an open one is no longer open. What becomes of a connection that the queue has no room for is the system's: Linux lets the client wait, macOS refuses it. When the number of open connections reaches the limit, the server logs the record of section 5.3; it does not log it again before the number has been at most half the limit, rounded down.

### Time limits

Every time is read from `clock`, and every wait is one sleep of `clock`.

- T1. When a connection is accepted, the server reads the clock once: `a`. Until the request of the connection is whole, it holds one sleep, `sleep_until(a + limits.request_timeout)`. When the sleep completes first, the connection is closed: no answer is written and nothing is dispatched.
- T2. A request is *whole* when its head is read and its body is read as Q3 says. At that moment the sleep of T1 is dropped: before `dispatch` is called and before an answer is handed on.
- T3. While `dispatch` runs, the server holds no sleep for the connection. A command has no time limit in the server.
- T4. When the answer of a connection is ready, because `dispatch` has returned or the server has found the answer itself, the server reads the clock once: `r`. Until the connection has ended, it holds one sleep, `sleep_until(r + limits.answer_timeout)`. When the sleep completes first, the connection is closed, whatever part of the answer was written.
- T5. So the sleeps that connections hold are exactly these: one for every connection whose request is not whole, and one for every connection whose answer is ready and that has not ended. A connection that ends drops its sleep.

### Errors of accept

- X1. An error of `accept` does not end `serve` and is not returned. The first error after a successful `accept`, or after the start, is logged with the record of section 5.3; further errors in a row are not logged.
- X2. After an error the server reads the clock once, `f`, and does not call `accept` again until one of its open connections is no longer open or the sleep `sleep_until(f + ACCEPT_PAUSE)` has completed, whichever comes first.

### The stop

- Z1. `serve` looks at `shutdown` before it accepts the first connection and before every wait. When `shutdown` is complete at the call, no connection is accepted.
- Z2. From the moment `serve` finds `shutdown` complete, the server is *stopping*; it reads the clock once: `s`. A request that becomes whole while the server is stopping and that Q1 would dispatch is answered with the code `unavailable` and the message of section 5.2, and `dispatch` is not called. The steps of Q1 before that are unchanged: an unknown path is still `unknown_command`. While it is stopping, the server goes on accepting. A request on a connection that a client makes after `shutdown` has completed is never dispatched: `serve` has found `shutdown` complete before the task of such a connection runs for the first time.
- Z3. A connection is *busy* from the call of `dispatch` for its request until it is no longer open (N6). `serve` returns as soon as the server is stopping and no connection is busy. While it is stopping and a connection is busy, it holds one sleep, `sleep_until(s + limits.drain_timeout)`, and returns when that sleep completes.
- Z4. When `serve` returns, every connection that is left is closed without an answer, and every call of `dispatch` that has not returned is dropped: the command stops where it waits. For each such call the record of section 5.3 is logged.
- Z5. Before it returns, `serve` removes the socket file when the path still names the file that `bind` created, by the device and inode numbers of F1. A path that names nothing is fine. A path that names another file is left alone, and a removal that fails leaves the file; each logs its record of section 5.3.
- Z6. `serve` returns `()`. After it has returned, the socket is closed, and the server holds no task, no sleep and no connection.

### Lightness

- L1. A server with no open connection, no error of `accept` waiting and no stop in progress holds no sleep of the clock and does no work: it is one task that waits for a connection or for `shutdown`.
- L2. The server starts no thread and no process, and asks no directory service (I3).
- L3. An open connection keeps at most the head of its request, at most `MAX_REQUEST_BYTES` bytes of its body and one answer. `limits.max_connections` bounds their number.

### The skeleton daemon

- K1. `pero daemon` binds its socket with `SocketAccess::Owner` and serves `Commands::new(backend)` of the skeleton backend with the clock of the binary and `Limits::default()`.
- K2. The skeleton backend answers `run_start` as before (020, E2 to E8). It answers `workflow_schema` with `workflow_schema_response()` for a caller whose user `pero_platform::user_by_uid` finds, and as 020, E2 says for a caller without one. It answers each of the other seventeen commands with the code `unavailable` and the message `the skeleton does not serve the command <name>`. All of that comes after the request is read (C2), so a body that is no request of its command is `bad_request` for every command. This replaces 020, E1.
- K3. The order of the start is that of 020, statement D2 of “The daemon”: the socket is bound before the data root is created. 300 changes the order (130, section 10).
- K4. On SIGTERM or SIGINT the daemon stops as Z1 to Z6 say, then logs `stopping on the signal …` and exits with 0, as before.

### The harness

- HS1. `Served::start` returns only after `Listener::bind` has returned on the server thread, so a connection that the test makes after it is accepted or waits in the queue of the socket.
- HS2. The thread runs `serve(listener, Rc::new(make()), clock, limits, shutdown)` and nothing else; `make` is called on that thread, so the `Dispatch` need not be `Send`.
- HS3. `begin_stop` completes `shutdown`. `stopped` is true once `serve` has returned.
- HS4. `stop` and nothing else of `Served` waits, and it waits through `wait_for`. A test waits for a state of the server only through `wait_for`.
- HS5. `Served` starts no process and sends no signal. Dropping it never blocks and never panics.
- HS6. The rules of 020 for the harness hold: `pero` is started only through `Sandbox`, and H11 and H15 are not touched.

## 7. Examples

A request and its answer, byte for byte, with `\r\n` written as a line break. The header names of an answer are in lower case, as `hyper` writes them.

```text
POST /v1/workflow_schema HTTP/1.1
Host: pero
Content-Length: 0

HTTP/1.1 200 OK
content-type: application/json
connection: close
content-length: <the length of the body>

{"schema":{…}}
```

The length of the body follows the workflow types of 011; a test compares with `workflow_schema()` and not with a text (016, Ex25).

```text
GET /v1/run_start HTTP/1.1
Host: pero
Content-Length: 0

HTTP/1.1 405 Method Not Allowed
content-type: application/json
allow: POST
connection: close
content-length: 111

{"error":{"code":"method_not_allowed","message":"the command run_start is called with POST, not with \"GET\""}}
```

The order of the headers of an answer is not fixed. A test compares the body with `encode_error(&route("GET", "/v1/run_start").unwrap_err())` and not with this text.

The answer to a request that becomes whole during a stop, while another command is in flight:

```text
HTTP/1.1 503 Service Unavailable
content-type: application/json
connection: close
content-length: 67

{"error":{"code":"unavailable","message":"the daemon is stopping"}}
```

The last lines of the standard error of a daemon that finds another one on its socket, and of one that finds a regular file there:

```text
pero: cannot listen on the socket /tmp/x/pero.sock: another process is listening on it
pero: cannot listen on the socket /tmp/x/pero.sock: the path exists and is not a socket
```

## 8. Dependencies

No crate is added to the workspace.

- `pero-api` gets `pero-platform` under `[dependencies]` (it is under `[dev-dependencies]` today), for `current_uid()` (F1, step 6).
- `pero-api` may turn on the feature `sync` of `tokio`, for the signal between a connection and its command. In its manifest `time`, `rt-multi-thread` and `full` stay off.
- The acceptance crate gets `pero-api` and `tokio` (features `rt`, `net` and, if needed, `sync`) under `[dependencies]`, for `Served`. `tokio` is under its `[dev-dependencies]` today, and stays there with the features that the tests of other tasks use.
- `Cargo.lock` changes by one line: `"pero-api",` in the list of `pero-acceptance`. It names the other two already, and it does not record features.

## 9. Files this task may touch

The developer:

- `crates/pero-api/src/server.rs`, or a folder `crates/pero-api/src/server/` in its place; `crates/pero-api/src/lib.rs` (doc comment); `crates/pero-api/src/tests.rs`, or test files next to it; `crates/pero-api/Cargo.toml`.
- `crates/pero/src/daemon.rs`, `crates/pero/src/backend.rs`, `crates/pero/src/tests.rs` (section 5.4).
- `Cargo.lock`, as far as the two manifests change it.
- `tasks/150-api-server/notes.md`.

The acceptance test author:

- `tests/acceptance/src/served.rs` (new), two lines of `tests/acceptance/src/lib.rs`, `tests/acceptance/Cargo.toml`, and `Cargo.lock` as far as that manifest changes it.
- `tests/acceptance/tests/api_server/` (new), one test target with a `main.rs` that lists its modules.

Not touched: `crates/pero-api/src/client.rs` and `cli.rs`, `crates/pero-contracts`, `crates/pero-platform`, every other file of `crates/pero`, the frozen tests of other tasks.

## 10. Split

The board line does not fit one pull request. The estimate for this task alone: about 750 lines of product code in `pero-api`, 150 changed lines in `pero`, 1 100 lines of unit tests, of which 700 exist and are adapted, 200 lines of harness and 1 500 lines of acceptance tests; about 3 700 lines in all, which is the size of 020. The stub engine for the twelve commands of 016 is about 1 000 lines with at least 100 test cases of its own (016 asks for one per cell of its two command tables and for the rules B21 to B43), and its model of the reload brings the 31 kind B cases.

The first part stays this task. The others, for the main session to put on the board:

| Id | Scope | Depends on |
| --- | --- | --- |
| 154-api-stub | The stub engine of `pero-api` for the workflow and the daemon commands except `daemon_reload`: an in-memory `Backend` with a seed that a test sets (spaces with their management mode, the identities and their levels, the accepted workflows with their history, variables, secret names, pools), which keeps the rules B1 to B3 and B21 to B37, B42 and B43 of 013 and 016 as far as a stub can. One test for every cell of the two command tables of 016, section 7 | 150, 016 |
| 155-api-stub-reload | `daemon_reload` of the stub engine: the model of B38 to B41 over files that a test seeds, with a path, a root, their bytes, what the two layers say of them and the order in which they are read. It owes the kind B cases 174 to 204 of 016 (section 11) | 154 |

Dependency lines that change:

- 151-api-runs: 154 and 114, in place of 150 and 114. It adds the run commands to the stub engine of 154.
- 152-cli: 151, as today, and 155 for the tests of `pero reload`.
- 153-mcp: unchanged.

How the parts meet: the stub engine is a value of the library, served in a test through `Commands` and `Served` (section 5.5), or called directly through `Handle::handle`. `pero daemon` never serves it (assumption A1). 300 passes its real backend to `Commands::new` and removes the skeleton backend; nothing of this task is replaced then.

## 11. The kind B cases 174 to 204 of 016

None of the 31 cases is a test of this task: after the split it has no model of the reload.

They go to 155, all 31. This design recommends that every one of them is a frozen acceptance test there, written against the public interface of the stub engine and run in the test process, with `Handle::handle` called directly. None of them can be a test over a socket, and none through the binary, for these reasons:

- The callers. The cases reload as `bob` and as `carol` and start from a record that `alice` left at `T0`. Over a socket the server passes the user id of the peer (I1), and every test process is one user. A direct call takes any `Caller::Local { uid }`, and the seed says which name and which level each user id has.
- The order of the files. Action (1) of case 202 reads the files in the opposite order. That is a property of the seed, not of a request.
- The records at the start. The starts S1 to S4 name accepted versions with their hashes, their times and who accepted them. A seed states them; nothing that a request can do produces a record of another user at an earlier time.
- The time. `T1` and `T2` are set on a `ManualClock` that the test holds.

Whether the model of the reload needs a task of its own was left to this design (016, design review 2, finding 2): it does, as 155. The same 31 cases are owed a second time by 222, for the real reload.

## 12. Notes for other tasks

The main session passes these on.

- **154, 155.** Build the stub engine as a public module of `pero-api`, with the seed as a public type, the clock passed in and the callers as user ids of the seed. Serve it in a test with `Commands::new(stub)` and `Served`; call it directly where a case needs another caller than the test user. Use `workflow_schema_response()`. No test fixes the version number of a workflow that returns after a removal (016, design review 2, finding 7): 111 owns it and says the count goes on. `Served` and the socket of a `Sandbox` are what a test of a client command needs: `sb.pero(&[…])` talks to whatever listens on `sb.socket()`.
- **151.** The server limits no answer (R4): keep the answers of `run_log` within their `LogBudget`, in bytes. A request that waits holds one of the 64 connections (N6), so following a log stays what 013, D15 makes it, a new request with `after`, and no command waits for an event. From 110, design review 1, finding 8, which was passed to 150 and belongs to the run commands: an address from `active_runs()` can have no run, and one damaged document fails a whole list. Recommended: a list leaves such an entry out and the backend logs it, and `run_show` of a damaged run is `internal`; one bad run must not make every list of its space fail.
- **152, 153.** One request per connection (N1): open a connection for every call, as `Client::post` does. On macOS a connection can be refused although the daemon runs, when 64 connections are open and the queue behind them is full (N6); a client then reports what it reports for a daemon that does not run. An answer that is not in the error format can come from `hyper` (M1) and reaches a command as `ClientError::Response`; no client of Pero provokes it. `unavailable` with `the daemon is stopping` is what a command gets while a daemon stops. A client has 30 seconds to send a request and 30 to take the answer (T1, T4), by the clock of the daemon. The body of a `HEAD` request has no answer body by HTTP, and `http_request` of the harness waits for one: no test sends `HEAD` through it.
- **160.** `pero ui` forwards a request by opening a connection of its own, so the daemon sees the user that runs `pero ui`, and nothing that the browser sends can name another one (I1). `serve` of this task is for a Unix socket only; the local port is a listener of your own.
- **161.** If the pages need a stub daemon as a process, that is a task of its own: this task and 154 give a library value and a server in a test process.
- **140.** The input of authentication is `Caller::Local { uid }`. The server never calls `user_by_uid` (I3); a backend that does so on the one thread stops every connection and the scheduler while a directory service answers, so cache the answer or ask on a blocking thread. With `SocketAccess::Owner` the user id 0 is admitted next to the user of the daemon (I4).
- **133, 300.** Which access the daemon binds with is yours. Proposed (assumption A3): `Owner`, unless the configuration gives a level to an identity other than the user of the daemon; then `Everyone`. A daemon without any access configuration must bind with `Owner`: test case 1 freezes the mode `0600` for the sandbox. Use `Everyone` only when every command goes through the access guard.
- **300.** Pass the real backend to `Commands::new`; test case 20 freezes that every command of the binary decodes its request before anything else. Create the folder of the data root, then bind (130). Decide the guard against two daemons on one data root (assumption A4, F5): a lock on a file of the data root, taken before the socket is touched and held until the process ends, closes F5 for daemons that share a data root; `std::fs::File::try_lock` needs no platform code. Stop the server first and the engine after it: `serve` returns when the commands in flight have ended. A socket file that somebody removes while the daemon runs is not noticed (assumption A17).
- **220.** A `workflow_check` that is still running when a stop ends is dropped where it waits (Z4). A probe must not outlive that: end it when its future is dropped.
- **232.** The stop can take `DRAIN_TIMEOUT`, 10 seconds, before the engine stops; give the service more than that. For a daemon that several users reach, the folder of the socket decides who can connect (D12).
- **The contracts owner.** 013, S1 says that `route` gets the target “as it stands in the request line”; the server gives it the target without a fragment (Q2, assumption A9). And 013 defines no largest answer (assumption A11).

## 13. Assumptions

Recorded in `docs/open-questions.md`, section `150-api-server`, with the same numbers. A1, A3 and A4 are marked there for the person.

- A1. The stub engine is a value of the library `pero-api`. It is served in tests and never by `pero daemon`; no command of the binary starts a stub daemon. It is built by 154 and 155, not by this task.
- A2. One request per connection.
- A3. The socket file has the mode `0600` or `0666`. There is no setting for the mode and none for a group. Which of the two a daemon uses is decided by 300 with 133.
- A4. A socket file that nobody listens on is removed at the start. Two daemons that start at the same moment can both do so, and on macOS a living daemon with a full queue looks like a dead one (F5); a guard on the data root is 300's.
- A5. A request has 30 seconds and an answer has 30 seconds, by the clock; a command has no limit. A request that is late is closed without an answer, because the contracts have no code for it.
- A6. At most 64 open connections, as a constant.
- A7. A stop waits at most 10 seconds for commands in flight and answers `unavailable` meanwhile; what is still running then is dropped.
- A8. An error of `accept` never ends the server; it tries again after a second or when a connection ends.
- A9. A fragment in a request target is dropped by the HTTP parser.
- A10. Bytes that are no HTTP request are answered by `hyper`, outside the error format.
- A11. The server limits no answer.
- A12. A status outside 200 to 599 from a dispatch is answered `internal`.
- A13. A dispatched command is not cancelled by its client, and a dispatch that panics is answered `internal`.
- A14. The head of a request has at most 16 384 bytes.
- A15. The skeleton backend serves `workflow_schema` and answers the other seventeen commands `unavailable`, `daemon_status` among them, until 300.
- A16. With `SocketAccess::Owner` the user id 0 is admitted.
- A17. A socket file that is removed while the daemon runs is not noticed.
