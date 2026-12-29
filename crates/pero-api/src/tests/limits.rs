//! Unit tests of the limit on open connections and of the errors of `accept`: the cases 65
//! and 66 of 150-api-server, over a source of connections of the test.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use log::Level;
use pero_contracts::{Clock, Duration, ManualClock};
use tokio::net::{UnixListener, UnixStream};
use tokio::task::JoinHandle;

use super::{
    Recording, captured, exchange, one_answer, request_bytes, rest, send, settle, shared,
    socket_in_temp, start_with, t0, until,
};
use crate::server::{ACCEPT_PAUSE, Limits, Listener, SocketAccess, Source, serve_from};

/// A socket whose `accept` fails when the test says so, and that counts how often it was
/// asked for a connection. The server asks anew at every pass of its loop, so a count can
/// grow while one connection is waited for; what a test relies on is that it does not grow
/// while the server may not accept.
struct Flaky {
    inner: UnixListener,
    /// Whether the next answers are failures, in their order. An answer beyond the list is
    /// a connection.
    plan: RefCell<VecDeque<bool>>,
    asked: Rc<Cell<usize>>,
}

impl Source for Flaky {
    async fn accept(&self) -> std::io::Result<UnixStream> {
        self.asked.set(self.asked.get() + 1);
        if self.plan.borrow().front() == Some(&true) {
            self.plan.borrow_mut().pop_front();
            return Err(std::io::Error::other("too many open files"));
        }
        let accepted = Source::accept(&self.inner).await;
        self.plan.borrow_mut().pop_front();
        accepted
    }
}

/// A server over a flaky source.
struct Flaked {
    _temp: tempfile::TempDir,
    socket: std::path::PathBuf,
    clock: ManualClock,
    dispatch: Rc<Recording>,
    asked: Rc<Cell<usize>>,
    task: JoinHandle<()>,
}

async fn flaky(plan: &[bool], limits: Limits) -> Flaked {
    let (temp, socket) = socket_in_temp();
    let listener = Listener::bind(&socket, SocketAccess::Owner).await.unwrap();
    let (inner, door) = listener.into_parts();
    let asked = Rc::new(Cell::new(0));
    let source = Flaky {
        inner,
        plan: RefCell::new(plan.iter().copied().collect()),
        asked: Rc::clone(&asked),
    };
    let dispatch = Recording::new(418, b"xyz");
    let clock = ManualClock::new(t0());
    let task = tokio::task::spawn_local(serve_from(
        source,
        door,
        Rc::clone(&dispatch),
        shared(&clock),
        limits,
        std::future::pending(),
    ));
    Flaked {
        _temp: temp,
        socket,
        clock,
        dispatch,
        asked,
        task,
    }
}

fn after(seconds: u64) -> pero_contracts::Timestamp {
    t0().checked_add(Duration::from_secs(seconds)).unwrap()
}

fn plain() -> Vec<u8> {
    request_bytes("POST", "/v1/run_start", b"abc")
}

fn waiting() -> Vec<u8> {
    request_bytes("POST", "/v1/run_start", b"wait")
}

/// Case 65 (X1, X2), the first run: the pause ends with the clock.
#[tokio::test(flavor = "local")]
async fn an_error_of_accept_pauses_the_server_for_a_second_and_does_not_end_it() {
    captured::start();
    let server = flaky(&[true, true], Limits::default()).await;

    // The first failure: one sleep, a second after the failure, and no further `accept`.
    until("the listener to be asked for its first connection", || {
        server.asked.get() == 1
    })
    .await;
    settle().await;
    assert_eq!(server.asked.get(), 1);
    assert_eq!(server.clock.pending_sleeps(), 1);
    assert_eq!(server.clock.next_deadline(), Some(after(1)));
    assert!(!server.task.is_finished());

    // The second failure, a second later: the same again, counted from that failure.
    server.clock.advance(ACCEPT_PAUSE);
    until("the listener to be asked again after the pause", || {
        server.asked.get() == 2
    })
    .await;
    settle().await;
    assert_eq!(server.asked.get(), 2);
    assert_eq!(server.clock.pending_sleeps(), 1);
    assert_eq!(server.clock.next_deadline(), Some(after(2)));

    // Only the first error of a row is logged.
    let record = format!(
        "cannot accept a connection on the socket {}: too many open files",
        server.socket.display()
    );
    assert_eq!(captured::at(Level::Warn), [record]);

    // A request that comes after the failures is answered.
    server.clock.advance(ACCEPT_PAUSE);
    let answer = one_answer(&exchange(&server.socket, &plain()).await);
    assert_eq!(answer, (418, b"xyz".to_vec()));
    assert!(!server.task.is_finished());
    assert_eq!(captured::at(Level::Warn).len(), 1);
}

/// Case 65 (X2), the second run: the pause ends when an open connection is no longer open,
/// with the clock not moved. And X1: an error after a successful `accept` is logged again.
#[tokio::test(flavor = "local")]
async fn a_pause_after_an_error_of_accept_ends_when_a_connection_is_no_longer_open() {
    captured::start();
    let server = flaky(&[true, false, true], Limits::default()).await;
    until("the listener to be asked for its first connection", || {
        server.asked.get() == 1
    })
    .await;
    server.clock.advance(ACCEPT_PAUSE);

    // The second call gives a connection, whose command waits; the third fails.
    let held = UnixStream::connect(&server.socket).await.unwrap();
    send(&held, &waiting()).await;
    until(
        "the command of the one connection to start and the listener to be asked a third time",
        || server.dispatch.started() == 1 && server.asked.get() >= 3,
    )
    .await;
    let asked = server.asked.get();
    settle().await;
    assert_eq!(server.asked.get(), asked);
    assert_eq!(server.clock.pending_sleeps(), 1);
    assert_eq!(server.clock.next_deadline(), Some(after(2)));
    assert_eq!(captured::at(Level::Warn).len(), 2);

    // The command returns and its connection ends: `accept` is called again at once.
    server.dispatch.release.open();
    assert_eq!(one_answer(&rest(&held).await), (418, b"xyz".to_vec()));
    until("the listener to be asked a fourth time", || {
        server.asked.get() >= 4
    })
    .await;
    assert_eq!(server.clock.now(), after(1));
    until("the sleep of the pause to end", || {
        server.clock.pending_sleeps() == 0
    })
    .await;
    let answer = one_answer(&exchange(&server.socket, &plain()).await);
    assert_eq!(answer, (418, b"xyz".to_vec()));
}

/// Case 66 (N6): while as many connections are open as the limit says, the source is not
/// asked for another one, and a connection is open until its command has returned.
#[tokio::test(flavor = "local")]
async fn the_source_is_not_asked_for_a_connection_beyond_the_limit() {
    captured::start();
    let limits = Limits {
        max_connections: 2,
        ..Limits::default()
    };
    let server = flaky(&[], limits).await;

    let first = UnixStream::connect(&server.socket).await.unwrap();
    send(&first, &waiting()).await;
    let second = UnixStream::connect(&server.socket).await.unwrap();
    send(&second, &waiting()).await;
    until("two commands to start", || server.dispatch.started() == 2).await;
    let limit = "the limit of 2 open connections is reached, further connections wait";
    assert_eq!(captured::at(Level::Warn), [limit]);

    // The third connection waits in the queue of the socket.
    let third = UnixStream::connect(&server.socket).await.unwrap();
    send(&third, &plain()).await;
    let asked = server.asked.get();
    settle().await;
    assert_eq!(server.asked.get(), asked);

    // The clients of the two leave. Their commands have not returned, so both connections
    // are still open.
    drop(first);
    drop(second);
    settle().await;
    assert_eq!(server.asked.get(), asked);
    assert_eq!(server.dispatch.started(), 2);

    // The commands return: there is room, and the third connection is served.
    server.dispatch.release.open();
    assert_eq!(one_answer(&rest(&third).await), (418, b"xyz".to_vec()));
    assert!(server.asked.get() > asked);
    assert_eq!(server.dispatch.finished.get(), 3);
}

/// Case 66 (5.1): a limit of 0 is taken as 1.
#[tokio::test(flavor = "local")]
async fn a_limit_of_no_connection_is_a_limit_of_one() {
    captured::start();
    let limits = Limits {
        max_connections: 0,
        ..Limits::default()
    };
    let server = flaky(&[], limits).await;

    let first = UnixStream::connect(&server.socket).await.unwrap();
    send(&first, &waiting()).await;
    until("the command of the first connection to start", || {
        server.dispatch.started() == 1
    })
    .await;
    let asked = server.asked.get();
    let second = UnixStream::connect(&server.socket).await.unwrap();
    send(&second, &plain()).await;
    settle().await;
    assert_eq!(server.asked.get(), asked);
    assert_eq!(
        captured::at(Level::Warn),
        ["the limit of 1 open connections is reached, further connections wait"]
    );

    server.dispatch.release.open();
    assert_eq!(one_answer(&rest(&first).await), (418, b"xyz".to_vec()));
    assert_eq!(one_answer(&rest(&second).await), (418, b"xyz".to_vec()));
    assert_eq!(server.dispatch.started(), 2);
}

/// Case 66 (N6): reaching the limit is logged once, and again only after the number of open
/// connections has been at most half the limit.
#[tokio::test(flavor = "local")]
async fn reaching_the_limit_is_logged_again_only_after_half_of_it_was_free() {
    captured::start();
    let limits = Limits {
        max_connections: 4,
        ..Limits::default()
    };
    let served = start_with(Recording::new(418, b"xyz"), SocketAccess::Owner, limits).await;
    let clock = served.clock.clone();
    // A connection that sends nothing is open and holds the one sleep of its request, so
    // the number of sleeps is the number of open connections.
    let connect = || UnixStream::connect(&served.socket);
    let warnings = || captured::at(Level::Warn).len();

    let mut open = Vec::new();
    for _ in 0..4 {
        open.push(connect().await.unwrap());
    }
    until("four connections to hold a sleep", || {
        clock.pending_sleeps() == 4
    })
    .await;
    assert_eq!(warnings(), 1);

    // Three are open, then four again: three is more than half of four.
    open.pop();
    until("three connections to hold a sleep", || {
        clock.pending_sleeps() == 3
    })
    .await;
    open.push(connect().await.unwrap());
    until("four connections to hold a sleep again", || {
        clock.pending_sleeps() == 4
    })
    .await;
    assert_eq!(warnings(), 1);

    // Two are open, which is half the limit, then four again.
    open.pop();
    open.pop();
    until("two connections to hold a sleep", || {
        clock.pending_sleeps() == 2
    })
    .await;
    open.push(connect().await.unwrap());
    open.push(connect().await.unwrap());
    until("four connections to hold a sleep a third time", || {
        clock.pending_sleeps() == 4
    })
    .await;
    assert_eq!(warnings(), 2);
    assert_eq!(
        captured::at(Level::Warn)[1],
        "the limit of 4 open connections is reached, further connections wait"
    );

    // A fifth connection waits: it gets its place when one of the four has gone.
    let fifth = connect().await.unwrap();
    send(&fifth, &plain()).await;
    settle().await;
    assert_eq!(clock.pending_sleeps(), 4);
    open.pop();
    assert_eq!(one_answer(&rest(&fifth).await), (418, b"xyz".to_vec()));
    drop(open);
    served.stop().await;
}
