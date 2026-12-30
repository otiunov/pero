//! Unit tests of one request, of the answers, of the commands and of the stop: the cases 51
//! to 57 of 020-skeleton as 150 changes them, and the cases 60 to 64, 69 to 73 and 77 of
//! 150-api-server.

use std::cell::RefCell;
use std::rc::Rc;

use hyper::Method;
use log::Level;
use pero_contracts::api::{
    ApiError, COMMANDS, Caller, Command, CommandInfo, ErrorCode, Handle, MAX_REQUEST_BYTES,
    RunStartRequest, decode_request, encode_error, encode_response, route,
};
use pero_contracts::{Clock, Duration, RunId};
use tokio::net::UnixStream;

use super::{
    Fixed, Gate, Recording, bounded, captured, conflict, ended, err, error_of, exchange, me,
    one_answer, request, request_bytes, rest, run_response, send, settle, shared, skipped_for_root,
    socket_in_temp, start, start_with, t0, until,
};
use crate::server::{
    ACCEPT_PAUSE, ANSWER_TIMEOUT, Commands, DRAIN_TIMEOUT, Dispatch, Door, Limits, Listener,
    MAX_CONNECTIONS, MAX_HEAD_BYTES, REQUEST_TIMEOUT, SocketAccess, Source, admits, answer, serve,
    serve_from, workflow_schema_response,
};

/// 020, case 51 (150: Q1, Q3, R1), with the request of 020, design review 2, finding 17.
#[tokio::test(flavor = "local")]
async fn a_request_that_route_refuses_is_answered_without_the_dispatch() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;

    let a = served
        .connect()
        .await
        .request(Method::GET, "/v1/run_start", b"")
        .await;
    assert_eq!(a.status, 405);
    assert_eq!(a.header("allow"), Some("POST"));
    assert_eq!(a.header("content-type"), Some("application/json"));
    assert_eq!(
        a.body,
        encode_error(&route("GET", "/v1/run_start").unwrap_err()).1
    );

    let a = served
        .connect()
        .await
        .request(Method::POST, "/v1/nope", b"{}")
        .await;
    assert_eq!(a.status, 404);
    assert_eq!(a.header("allow"), None);
    assert_eq!(a.header("content-type"), Some("application/json"));
    assert_eq!(
        a.body,
        encode_error(&route("POST", "/v1/nope").unwrap_err()).1
    );

    // The route decides before the length of the body does.
    let big = vec![b' '; MAX_REQUEST_BYTES + 1];
    let (status, body) = bounded(
        "the answer to a large request for no command",
        served.client().post("/v1/nope", big),
    )
    .await
    .unwrap();
    assert_eq!(status, 404);
    assert_eq!(error_of(&body).code, ErrorCode::UnknownCommand);

    // A query is part of the target.
    let (status, _) = bounded(
        "the answer to a target with a query",
        served.client().post("/v1/run_start?x=1", Vec::new()),
    )
    .await
    .unwrap();
    assert_eq!(status, 404);

    assert!(dispatch.calls.borrow().is_empty());
}

/// Q3: the body of a request that the route refuses is read before the answer is sent. The
/// client writes a body that no socket buffer holds and only then reads: a server that
/// answered first and closed would leave the client with a failed write or without its
/// answer on Linux, and here the test sees that every byte was taken.
#[tokio::test(flavor = "local")]
async fn the_body_of_a_refused_request_is_read_before_the_answer() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;

    let stream = UnixStream::connect(&served.socket).await.unwrap();
    let body = vec![b' '; MAX_REQUEST_BYTES];
    // `send` returns only when the server has taken every byte.
    send(&stream, &request_bytes("POST", "/v1/nope", &body)).await;
    let answer = one_answer(&rest(&stream).await);
    assert_eq!(
        answer,
        encode_error(&route("POST", "/v1/nope").unwrap_err())
    );
    assert!(dispatch.calls.borrow().is_empty());
}

/// 020, case 52 (150: Q1, R1, R2, I1).
#[tokio::test(flavor = "local")]
async fn a_routed_request_is_dispatched_once_and_its_answer_is_passed_on_unchanged() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;

    let a = served
        .connect()
        .await
        .request(Method::POST, "/v1/run_start", b"abc")
        .await;
    assert_eq!(a.status, 418);
    assert_eq!(a.body, b"xyz");
    assert_eq!(a.header("content-type"), Some("application/json"));
    assert_eq!(a.header("content-length"), Some("3"));
    assert_eq!(a.header("connection"), Some("close"));
    assert_eq!(a.header("date"), None);

    let calls = dispatch.calls.borrow();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "run_start");
    assert_eq!(calls[0].1, me());
    assert_eq!(calls[0].2, b"abc");
}

/// 020, case 53 (150: Q4).
#[tokio::test(flavor = "local")]
async fn a_body_beyond_the_limit_is_too_large_and_the_limit_itself_is_passed_on_whole() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;

    let big = vec![b' '; MAX_REQUEST_BYTES + 1];
    let (status, body) = bounded(
        "the answer to a body beyond the limit",
        served.client().post("/v1/run_start", big),
    )
    .await
    .unwrap();
    assert_eq!(status, 413);
    let error = error_of(&body);
    assert_eq!(error.code, ErrorCode::TooLarge);
    assert_eq!(
        error.message,
        "the request of run_start has more than 1048576 bytes"
    );
    assert!(dispatch.calls.borrow().is_empty());

    let full = vec![b'x'; MAX_REQUEST_BYTES];
    let (status, body) = bounded(
        "the answer to a body of the limit itself",
        served.client().post("/v1/run_start", full.clone()),
    )
    .await
    .unwrap();
    assert_eq!((status, body.as_slice()), (418, b"xyz".as_slice()));
    let calls = dispatch.calls.borrow();
    assert_eq!(calls.len(), 1);
    assert!(calls[0].2 == full);
}

/// 020, case 54 (013, S4).
#[tokio::test(flavor = "local")]
async fn answer_reads_the_request_calls_the_backend_and_writes_its_result() {
    let caller = Caller::Local { uid: 501 };
    let body = serde_json::to_vec(&request()).unwrap();

    for result in [Ok(run_response()), Err(conflict())] {
        let backend = Fixed::new(result.clone());
        let got = answer::<RunStartRequest, _>(&*backend, &caller, &body).await;
        assert_eq!(got, encode_response::<RunStartRequest>(&result));
        assert_eq!(*backend.calls.borrow(), [(caller.clone(), request())]);
    }

    let backend = Fixed::new(Ok(run_response()));
    let broken = br#"{"space":"#;
    let got = answer::<RunStartRequest, _>(&*backend, &caller, broken).await;
    let error = decode_request::<RunStartRequest>(broken).unwrap_err();
    assert_eq!(got, encode_error(&error));
    assert_eq!(got.0, 400);
    assert!(backend.calls.borrow().is_empty());
}

/// The second half of 020, case 55 (150: N2, N4): connections do not wait for each other.
#[tokio::test(flavor = "local")]
async fn connections_do_not_wait_for_each_other() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;

    let mut first = served.connect().await;
    let waiting = tokio::task::spawn_local(async move {
        first.request(Method::POST, "/v1/run_start", b"wait").await
    });
    // The first request has reached the dispatch and waits there.
    until("the command of the first connection to start", || {
        dispatch.started() == 1
    })
    .await;
    let a = served
        .connect()
        .await
        .request(Method::POST, "/v1/run_start", b"c")
        .await;
    assert_eq!(a.status, 418);
    assert!(!waiting.is_finished());
    assert_eq!(dispatch.started(), 2);

    dispatch.release.open();
    let a = bounded("the answer of the command that was released", waiting)
        .await
        .unwrap();
    assert_eq!((a.status, a.body.as_slice()), (418, b"xyz".as_slice()));
}

/// Case 73 (N1, Q7), in place of the first half of 020, case 55 and of 020, case 83: a
/// connection carries one request.
#[tokio::test(flavor = "local")]
async fn two_requests_on_one_connection_get_one_answer() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;

    let mut two = request_bytes("POST", "/v1/run_start", b"a");
    two.extend_from_slice(&request_bytes("POST", "/v1/run_start", b"b"));
    // The connection ends behind the first answer: `exchange` reads to its end.
    let answer = one_answer(&exchange(&served.socket, &two).await);
    assert_eq!(answer, (418, b"xyz".to_vec()));

    let calls = dispatch.calls.borrow();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].2, b"a");
}

/// 020, case 56 (150: Z3, Z5, Z6): `serve` now returns `()`.
#[tokio::test(flavor = "local")]
async fn serve_returns_and_removes_the_socket_file_when_shutdown_completes() {
    let served = start(Recording::new(418, b"xyz")).await;
    assert!(served.socket.exists());
    bounded(
        "the answer to a request before the stop",
        served.client().post("/v1/run_start", Vec::new()),
    )
    .await
    .unwrap();

    let socket = served.socket.clone();
    let folder = served.temp.path().to_path_buf();
    let clock = served.clock.clone();
    served.shutdown.open();
    ended(served.task).await;
    assert!(!socket.exists());
    assert!(folder.exists());
    assert_eq!(clock.pending_sleeps(), 0);
}

/// 020, case 57 (150: M1, M5).
#[tokio::test(flavor = "local")]
async fn bytes_that_are_not_http_leave_the_server_serving() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;

    let answer = exchange(&served.socket, b"this is not http\r\n\r\n").await;
    // What `hyper` answers by itself is not in the error format.
    assert!(answer.is_empty() || answer.starts_with(b"HTTP/1.1 400"));

    let (status, body) = bounded(
        "the answer to a request after bytes that are not HTTP",
        served.client().post("/v1/run_start", b"abc".to_vec()),
    )
    .await
    .unwrap();
    assert_eq!((status, body.as_slice()), (418, b"xyz".as_slice()));
    assert!(!served.task.is_finished());
    assert_eq!(dispatch.started(), 1);
}

/// Every command of the table is routed to the dispatch with its own entry (Q1).
#[tokio::test(flavor = "local")]
async fn every_command_of_the_table_reaches_the_dispatch() {
    let dispatch = Recording::new(200, b"{}");
    let served = start(Rc::clone(&dispatch)).await;
    for info in COMMANDS {
        let target = format!("/v1/{}", info.name);
        bounded(
            "the answer to a request of a command of the table",
            served.client().post(&target, Vec::new()),
        )
        .await
        .unwrap();
    }
    let names: Vec<&str> = dispatch.calls.borrow().iter().map(|call| call.0).collect();
    let expected: Vec<&str> = COMMANDS.iter().map(|info| info.name).collect();
    assert_eq!(names, expected);
}

/// A backend with a `Handle` for every request type: each records the name of its command
/// and refuses.
#[derive(Default)]
struct Named {
    called: RefCell<Vec<&'static str>>,
}

impl<C: Command> Handle<C> for Named {
    async fn handle(&self, _caller: &Caller, _request: C) -> Result<C::Response, ApiError> {
        self.called.borrow_mut().push(C::NAME);
        Err(ApiError::new(
            ErrorCode::Conflict,
            format!("{} was called", C::NAME),
        ))
    }
}

/// A body that is a valid request of the command with this name.
fn valid_request(name: &str) -> String {
    let run_id = RunId::new(t0(), 7);
    let workflow = r#""space":"demo","workflow":"hello""#;
    match name {
        "run_start" | "workflow_show" | "workflow_delete" | "workflow_pause"
        | "workflow_resume" => format!("{{{workflow}}}"),
        "run_rerun" => format!(r#"{{{workflow},"run_id":"{run_id}","from_step":"hello"}}"#),
        "run_resume" | "run_cancel" | "run_show" => {
            format!(r#"{{{workflow},"run_id":"{run_id}"}}"#)
        }
        "run_log" => format!(r#"{{{workflow},"run_id":"{run_id}","step":"hello"}}"#),
        "run_list" | "workflow_list" | "workflow_schema" | "daemon_status" | "daemon_reload" => {
            "{}".to_owned()
        }
        "workflow_check" | "workflow_apply" => r#"{"space":"demo","yaml":"x"}"#.to_owned(),
        "secret_names" | "space_vars" => r#"{"space":"demo"}"#.to_owned(),
        other => panic!("the test has no request for the command {other}"),
    }
}

/// Case 60 (C1, C2), and 013, design review 1, finding 5: every entry of `COMMANDS` has an
/// arm, and the arm has the request type of its command.
#[tokio::test(flavor = "local")]
async fn every_command_of_the_table_has_its_own_arm() {
    let commands = Commands::new(Named::default());
    let caller = Caller::Local { uid: 501 };
    let mut seen = 0;
    for info in COMMANDS {
        let body = valid_request(info.name);
        let (status, answer) = commands.dispatch(info, &caller, body.as_bytes()).await;
        assert_eq!(status, 409, "{}", info.name);
        assert_eq!(
            error_of(&answer).message,
            format!("{} was called", info.name)
        );
        assert_eq!(*commands.backend().called.borrow(), [info.name]);
        commands.backend().called.borrow_mut().clear();

        // A body that is no request of the command does not reach the backend (C2).
        let (status, answer) = commands.dispatch(info, &caller, b"[]").await;
        assert_eq!(status, 400, "{}", info.name);
        assert_eq!(
            error_of(&answer).message,
            format!(
                "the request of {} is not valid: expected a JSON object",
                info.name
            )
        );
        assert!(commands.backend().called.borrow().is_empty());
        seen += 1;
    }
    assert_eq!(seen, COMMANDS.len());
    assert_eq!(seen, 19);
}

/// An entry that the table does not hold. Its other members are those of a real entry: only
/// the name is looked at.
static NOPE: CommandInfo = CommandInfo {
    name: "nope",
    ..COMMANDS[0]
};

/// Case 61 (C3).
#[tokio::test(flavor = "local")]
async fn a_command_without_an_arm_is_a_fault_of_the_daemon() {
    captured::start();
    let commands = Commands::new(Named::default());
    let got = commands
        .dispatch(&NOPE, &Caller::Local { uid: 501 }, b"{}")
        .await;
    let message = "the server has no handler for the command nope";
    assert_eq!(got, err(ErrorCode::Internal, message));
    assert!(commands.backend().called.borrow().is_empty());
    assert_eq!(captured::at(Level::Error), [message]);
}

/// Case 62 (5.1, F2).
#[test]
fn the_constants_the_default_limits_the_modes_and_the_backend_of_commands() {
    assert_eq!(MAX_CONNECTIONS, 64);
    assert_eq!(MAX_HEAD_BYTES, 16_384);
    assert_eq!(REQUEST_TIMEOUT, Duration::from_secs(30));
    assert_eq!(ANSWER_TIMEOUT, Duration::from_secs(30));
    assert_eq!(DRAIN_TIMEOUT, Duration::from_secs(10));
    assert_eq!(ACCEPT_PAUSE, Duration::from_secs(1));
    assert_eq!(
        Limits::default(),
        Limits {
            max_connections: MAX_CONNECTIONS,
            request_timeout: REQUEST_TIMEOUT,
            answer_timeout: ANSWER_TIMEOUT,
            drain_timeout: DRAIN_TIMEOUT,
        }
    );
    assert_eq!(SocketAccess::Owner.mode(), 0o600);
    assert_eq!(SocketAccess::Everyone.mode(), 0o666);
    assert_eq!(*Commands::new(7_u8).backend(), 7);
}

/// A user id that is neither the one of the test nor 0.
fn another_uid() -> u32 {
    match pero_platform::current_uid() {
        1 => 2,
        _ => 1,
    }
}

/// A server on a socket of its own whose door the test may change before it serves. The
/// connections of `early` are made before `serve` is called: they wait in the queue of the
/// socket, as a connection does that was made before the mode of the file was set.
async fn serve_through_door(
    access: SocketAccess,
    change: impl FnOnce(&mut Door),
    early: usize,
) -> (
    tempfile::TempDir,
    std::path::PathBuf,
    Rc<Recording>,
    Vec<UnixStream>,
) {
    let (temp, socket) = socket_in_temp();
    let listener = Listener::bind(&socket, access).await.unwrap();
    let mut waiting = Vec::new();
    for _ in 0..early {
        waiting.push(UnixStream::connect(&socket).await.unwrap());
    }
    let (source, mut door) = listener.into_parts();
    change(&mut door);
    let dispatch = Recording::new(418, b"xyz");
    let clock = pero_contracts::ManualClock::new(t0());
    tokio::task::spawn_local(serve_from(
        source,
        door,
        Rc::clone(&dispatch),
        shared(&clock),
        Limits::default(),
        std::future::pending(),
    ));
    (temp, socket, dispatch, waiting)
}

/// Case 63 (I4, F3), and design review 1, finding 14: the peer is checked for every accepted
/// connection, before a byte of it is read, also for one that waited in the queue.
#[tokio::test(flavor = "local")]
async fn with_owner_a_peer_that_is_not_the_user_of_the_daemon_is_closed_unread() {
    // 154, T4: for the user id 0 the listener admits the peer whatever user id it holds (150,
    // I4), and the test would wait for a close that never comes. A skipped test is counted as
    // passed, and the helper says that it was skipped.
    if skipped_for_root(
        "with_owner_a_peer_that_is_not_the_user_of_the_daemon_is_closed_unread",
        "which a listener admits whatever user id it holds",
    ) {
        return;
    }
    let mine = pero_platform::current_uid();
    captured::start();
    let other = another_uid();
    let whole = request_bytes("POST", "/v1/run_start", b"abc");

    // The listener holds another user id than the one of the peer.
    let (_temp, socket, dispatch, mut early) =
        serve_through_door(SocketAccess::Owner, |door| door.owner = other, 1).await;
    // A connection that sends nothing is closed all the same: the check needs no byte.
    let silent = UnixStream::connect(&socket).await.unwrap();
    assert!(rest(&silent).await.is_empty());
    // A whole request gets no answer.
    assert!(exchange(&socket, &whole).await.is_empty());
    // The connection that waited in the queue since before `serve` is treated alike.
    let waited = early.remove(0);
    assert!(rest(&waited).await.is_empty());
    assert_eq!(dispatch.started(), 0);
    let record = format!(
        "closed a connection of the user id {mine}: the socket {} admits only the user of the daemon",
        socket.display()
    );
    let warnings = captured::at(Level::Warn);
    assert_eq!(warnings.len(), 3, "{warnings:?}");
    assert!(warnings.iter().all(|text| *text == record), "{warnings:?}");

    // The listener holds the user id of the peer.
    let (_temp, socket, dispatch, _) = serve_through_door(SocketAccess::Owner, |_| {}, 0).await;
    let answer = one_answer(&exchange(&socket, &whole).await);
    assert_eq!(answer, (418, b"xyz".to_vec()));
    assert_eq!(dispatch.calls.borrow()[0].1, me());

    // With `Everyone` the kept user id is not looked at.
    let (_temp, socket, dispatch, _) =
        serve_through_door(SocketAccess::Everyone, |door| door.owner = other, 0).await;
    let answer = one_answer(&exchange(&socket, &whole).await);
    assert_eq!(answer, (418, b"xyz".to_vec()));
    assert_eq!(dispatch.calls.borrow()[0].1, me());
}

/// Case 63, the rule itself.
#[test]
fn owner_admits_the_kept_user_id_and_zero_and_everyone_admits_all() {
    for (access, owner, peer, admitted) in [
        (SocketAccess::Owner, 501, 501, true),
        (SocketAccess::Owner, 501, 0, true),
        (SocketAccess::Owner, 501, 502, false),
        (SocketAccess::Owner, 501, 1, false),
        (SocketAccess::Owner, 501, u32::MAX, false),
        (SocketAccess::Owner, 0, 0, true),
        (SocketAccess::Owner, 0, 501, false),
        (SocketAccess::Everyone, 501, 501, true),
        (SocketAccess::Everyone, 501, 0, true),
        (SocketAccess::Everyone, 501, 502, true),
        (SocketAccess::Everyone, 0, u32::MAX, true),
    ] {
        assert_eq!(
            admits(access, owner, peer),
            admitted,
            "{access:?} {owner} {peer}"
        );
    }
}

/// A socket that does not give the credentials of a peer.
struct NoCredentials(tokio::net::UnixListener);

impl Source for NoCredentials {
    async fn accept(&self) -> std::io::Result<UnixStream> {
        Source::accept(&self.0).await
    }

    fn peer_uid(&self, _stream: &UnixStream) -> std::io::Result<u32> {
        Err(std::io::Error::other("socket is not connected"))
    }
}

/// Case 64 (I2, Q1).
#[tokio::test(flavor = "local")]
async fn a_peer_without_credentials_is_unauthenticated_after_the_route() {
    for access in [SocketAccess::Owner, SocketAccess::Everyone] {
        let (_temp, socket) = socket_in_temp();
        let listener = Listener::bind(&socket, access).await.unwrap();
        let (source, door) = listener.into_parts();
        let dispatch = Recording::new(418, b"xyz");
        let clock = pero_contracts::ManualClock::new(t0());
        tokio::task::spawn_local(serve_from(
            NoCredentials(source),
            door,
            Rc::clone(&dispatch),
            shared(&clock),
            Limits::default(),
            std::future::pending(),
        ));

        let accepted = request_bytes("POST", "/v1/run_start", b"abc");
        assert_eq!(
            one_answer(&exchange(&socket, &accepted).await),
            err(
                ErrorCode::Unauthenticated,
                "cannot read the user id of the peer of the connection"
            )
        );
        // The route decides first.
        let refused = request_bytes("POST", "/v1/nope", b"abc");
        assert_eq!(
            one_answer(&exchange(&socket, &refused).await),
            encode_error(&route("POST", "/v1/nope").unwrap_err())
        );
        let refused = request_bytes("GET", "/v1/run_start", b"");
        assert_eq!(
            one_answer(&exchange(&socket, &refused).await),
            encode_error(&route("GET", "/v1/run_start").unwrap_err())
        );
        assert_eq!(dispatch.started(), 0);
    }
}

/// Case 69 (Z1, Z6).
#[tokio::test(flavor = "local")]
async fn a_shutdown_that_is_complete_at_the_call_accepts_nothing() {
    let (_temp, socket) = socket_in_temp();
    let listener = Listener::bind(&socket, SocketAccess::Owner).await.unwrap();
    // Made before `serve` is called: it waits in the queue of the socket.
    let early = UnixStream::connect(&socket).await.unwrap();
    send(&early, &request_bytes("POST", "/v1/run_start", b"abc")).await;

    let dispatch = Recording::new(418, b"xyz");
    let clock = pero_contracts::ManualClock::new(t0());
    serve(
        listener,
        Rc::clone(&dispatch),
        shared(&clock),
        Limits::default(),
        std::future::ready(()),
    )
    .await;

    assert_eq!(dispatch.started(), 0);
    assert!(rest(&early).await.is_empty());
    assert!(!socket.exists());
    assert_eq!(clock.pending_sleeps(), 0);
}

/// Case 70 (C5).
#[test]
fn the_answer_of_workflow_schema_holds_the_schema_of_the_contracts() {
    assert_eq!(
        workflow_schema_response().schema,
        pero_contracts::workflow::workflow_schema()
    );
}

/// Case 72 (Z3, Z4, 5.1): a time limit of zero has passed when it starts.
#[tokio::test(flavor = "local")]
async fn a_drain_time_of_zero_drops_the_command_at_once() {
    captured::start();
    let dispatch = Recording::new(418, b"xyz");
    let limits = Limits {
        drain_timeout: Duration::from_secs(0),
        ..Limits::default()
    };
    let served = start_with(Rc::clone(&dispatch), SocketAccess::Owner, limits).await;

    let stream = UnixStream::connect(&served.socket).await.unwrap();
    send(&stream, &request_bytes("POST", "/v1/run_start", b"wait")).await;
    until("the command to start before the stop", || {
        dispatch.started() == 1
    })
    .await;

    let clock = served.clock.clone();
    let socket = served.socket.clone();
    let _temp = served.temp;
    served.shutdown.open();
    ended(served.task).await;

    assert_eq!(clock.now(), t0());
    assert_eq!(clock.pending_sleeps(), 0);
    assert_eq!((dispatch.finished.get(), dispatch.dropped.get()), (0, 1));
    assert!(rest(&stream).await.is_empty());
    assert!(!socket.exists());
    assert_eq!(
        captured::at(Level::Warn),
        ["stopping with the command run_start still running"]
    );
}

/// Z2, Z3 and N3 in the process of the test: a stop answers `unavailable`, waits for the
/// command in flight and holds one sleep meanwhile.
#[tokio::test(flavor = "local")]
async fn a_stop_waits_for_the_command_in_flight_and_refuses_new_ones() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;

    let stream = UnixStream::connect(&served.socket).await.unwrap();
    send(&stream, &request_bytes("POST", "/v1/run_start", b"wait")).await;
    until("the command to start before the stop", || {
        dispatch.started() == 1
    })
    .await;
    assert_eq!(served.clock.pending_sleeps(), 0);

    served.shutdown.open();
    let late = request_bytes("POST", "/v1/run_start", b"abc");
    assert_eq!(
        one_answer(&exchange(&served.socket, &late).await),
        err(ErrorCode::Unavailable, "the daemon is stopping")
    );
    // The earlier steps answer as always.
    let unknown = request_bytes("POST", "/v1/nope", b"abc");
    assert_eq!(
        one_answer(&exchange(&served.socket, &unknown).await),
        encode_error(&route("POST", "/v1/nope").unwrap_err())
    );
    assert_eq!(dispatch.started(), 1);
    assert!(!served.task.is_finished());
    let drain = t0().checked_add(DRAIN_TIMEOUT).unwrap();
    // The two connections that were answered have ended: the one sleep is the one of the stop.
    until("the sleep of the drain", || {
        served.clock.pending_sleeps() == 1
    })
    .await;
    assert_eq!(served.clock.next_deadline(), Some(drain));

    dispatch.release.open();
    assert_eq!(one_answer(&rest(&stream).await), (418, b"xyz".to_vec()));
    ended(served.task).await;
    assert_eq!((dispatch.finished.get(), dispatch.dropped.get()), (1, 0));
    assert_eq!(served.clock.pending_sleeps(), 0);
    assert!(!served.socket.exists());
}

/// N3: a command runs to its end without its client.
#[tokio::test(flavor = "local")]
async fn a_command_runs_to_its_end_when_its_client_has_gone() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;

    let stream = UnixStream::connect(&served.socket).await.unwrap();
    send(&stream, &request_bytes("POST", "/v1/run_start", b"wait")).await;
    until("the command to start before its peer leaves", || {
        dispatch.started() == 1
    })
    .await;
    drop(stream);
    settle().await;
    assert_eq!((dispatch.finished.get(), dispatch.dropped.get()), (0, 0));

    dispatch.release.open();
    until("the command to finish after its peer has left", || {
        dispatch.finished.get() == 1
    })
    .await;
    assert_eq!(dispatch.dropped.get(), 0);
    served.stop().await;
}

/// N5 and R3: a dispatch that panics and a status that is no status of an answer are faults
/// of the daemon, and the server goes on.
#[tokio::test(flavor = "local")]
async fn a_panic_and_a_status_out_of_range_are_answered_internal_and_logged() {
    captured::start();
    let dispatch = Recording::new(600, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;

    let failed = "the command run_start failed inside the daemon";
    let panic = request_bytes("POST", "/v1/run_start", b"panic");
    assert_eq!(
        one_answer(&exchange(&served.socket, &panic).await),
        err(ErrorCode::Internal, failed)
    );
    let status = "the dispatch answered run_list with the status 600, which is not from 200 to 599";
    let plain = request_bytes("POST", "/v1/run_list", b"abc");
    assert_eq!(
        one_answer(&exchange(&served.socket, &plain).await),
        err(ErrorCode::Internal, status)
    );
    assert_eq!(captured::at(Level::Error), [failed, status]);
    assert!(!served.task.is_finished());
    served.stop().await;
}

/// Case 77 (Q1, Q2, R1): the answer to `HEAD` has the headers of the answer and no body.
#[tokio::test(flavor = "local")]
async fn a_head_request_gets_the_headers_of_its_answer_and_no_body() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;

    let bytes = exchange(
        &served.socket,
        b"HEAD /v1/run_start HTTP/1.1\r\nHost: pero\r\n\r\n",
    )
    .await;
    let text = String::from_utf8(bytes).unwrap();
    // Nothing follows the empty line that ends the head.
    let (head, after) = text.split_once("\r\n\r\n").unwrap();
    assert_eq!(after, "");
    let mut lines = head.split("\r\n");
    assert_eq!(lines.next(), Some("HTTP/1.1 405 Method Not Allowed"));
    let headers: Vec<&str> = lines.collect();
    let expected = encode_error(&route("HEAD", "/v1/run_start").unwrap_err()).1;
    assert!(headers.contains(&"allow: POST"), "{headers:?}");
    assert!(
        headers.contains(&"content-type: application/json"),
        "{headers:?}"
    );
    assert!(
        headers.contains(&format!("content-length: {}", expected.len()).as_str()),
        "{headers:?}"
    );
    assert!(headers.contains(&"connection: close"), "{headers:?}");
    assert_eq!(dispatch.started(), 0);
}

/// T1, T2, T4 and T5 in the process of the test: the one sleep of a connection.
#[tokio::test(flavor = "local")]
async fn a_connection_holds_the_sleep_of_its_request_then_none_then_the_one_of_its_answer() {
    let dispatch = Recording::new(418, b"xyz");
    let served = start(Rc::clone(&dispatch)).await;
    let clock = served.clock.clone();
    let after = |seconds| t0().checked_add(Duration::from_secs(seconds)).unwrap();
    // L1: an idle server holds no sleep.
    settle().await;
    assert_eq!(clock.pending_sleeps(), 0);

    // The request has 30 seconds from the moment the connection is accepted.
    let stream = UnixStream::connect(&served.socket).await.unwrap();
    until("the sleep of the request of the first connection", || {
        clock.next_deadline() == Some(after(30))
    })
    .await;
    assert_eq!(clock.pending_sleeps(), 1);
    clock.advance(Duration::from_secs(29));
    // While the command runs, the connection holds no sleep.
    send(&stream, &request_bytes("POST", "/v1/run_start", b"wait")).await;
    until("the command of the first connection to start", || {
        dispatch.started() == 1
    })
    .await;
    assert_eq!(clock.pending_sleeps(), 0);
    clock.advance(Duration::from_secs(100));
    // The answer has 30 seconds from the moment it is ready; a connection that has ended
    // holds no sleep.
    dispatch.release.open();
    assert_eq!(one_answer(&rest(&stream).await), (418, b"xyz".to_vec()));
    until("the sleep of the answer to end", || {
        clock.pending_sleeps() == 0
    })
    .await;

    // A request that is not whole when its time is over gets no answer.
    let late = UnixStream::connect(&served.socket).await.unwrap();
    send(&late, b"POST /v1/run_start HTTP/1.1\r\nHost: pe").await;
    until("the sleep of the request of the late connection", || {
        clock.next_deadline() == Some(after(159))
    })
    .await;
    clock.advance(Duration::from_secs(30));
    assert!(rest(&late).await.is_empty());
    assert_eq!(dispatch.started(), 1);
    until("the sleep of the late connection to end", || {
        clock.pending_sleeps() == 0
    })
    .await;
    served.stop().await;
}

/// A gate is what the tests complete a `shutdown` with; this keeps its type in use here.
#[tokio::test(flavor = "local")]
async fn a_stop_without_a_connection_returns_at_once() {
    let (_temp, socket) = socket_in_temp();
    let listener = Listener::bind(&socket, SocketAccess::Everyone)
        .await
        .unwrap();
    let gate = Rc::new(Gate::default());
    let stop = Rc::clone(&gate);
    let clock = pero_contracts::ManualClock::new(t0());
    let time = shared(&clock);
    let task = tokio::task::spawn_local(async move {
        serve(
            listener,
            Recording::new(418, b"xyz"),
            time,
            Limits::default(),
            stop.opened(),
        )
        .await;
    });
    settle().await;
    assert!(!task.is_finished());
    assert!(socket.exists());
    gate.open();
    ended(task).await;
    assert!(!socket.exists());
    assert_eq!(clock.pending_sleeps(), 0);
}
