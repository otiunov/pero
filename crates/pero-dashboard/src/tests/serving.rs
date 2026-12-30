//! Unit tests of the serving loop and of one request: case 63, and the faults that no
//! acceptance case holds, which are a server without the limit of connections and an answer
//! before the body is read.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::convert::Infallible;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll};

use bytes::Bytes;
use hyper::body::{Body, Frame};
use hyper::{Request, StatusCode};
use log::Level;
use pero_contracts::api::MAX_REQUEST_BYTES;
use pero_contracts::{Clock, ManualClock};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

use crate::answer::{HOST_TEXT, KEY_TEXT};
use crate::connection::respond;
use crate::keys::Keys;
use crate::serving::{ACCEPT_PAUSE, Source, UiLimits, listen, serve_from};

use super::{
    after, captured, connect, entropy, get, get_bytes, rest, send, settle, shared_for, t0, until,
};

/// A listener whose `accept` fails when the test says so, and that counts how often it was
/// asked for a connection. The server asks anew at every pass of its loop, so a count can
/// grow while one connection is waited for; what a test relies on is that it does not grow
/// while the server may not accept.
struct Flaky {
    inner: TcpListener,
    /// Whether the next answers are failures, in their order. An answer beyond the list is
    /// a connection.
    plan: RefCell<VecDeque<bool>>,
    asked: Rc<Cell<usize>>,
}

impl Source for Flaky {
    async fn accept(&self) -> std::io::Result<TcpStream> {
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

/// The serving loop over a flaky source.
struct Flaked {
    _temp: tempfile::TempDir,
    port: u16,
    keys: Keys,
    clock: ManualClock,
    asked: Rc<Cell<usize>>,
    task: JoinHandle<()>,
}

impl Flaked {
    /// The address of the first page.
    fn page(&self) -> String {
        format!("/{}/", self.keys.session())
    }
}

async fn flaky(seed: u8, plan: &[bool], limits: UiLimits) -> Flaked {
    let temp = tempfile::tempdir().unwrap();
    let (inner, port) = listen(0).await.unwrap();
    let keys = Keys::from_entropy(entropy(seed));
    let clock = ManualClock::new(t0());
    let asked = Rc::new(Cell::new(0));
    let source = Flaky {
        inner,
        plan: RefCell::new(plan.iter().copied().collect()),
        asked: Rc::clone(&asked),
    };
    let shared = shared_for(&temp, &clock, &keys, port, limits);
    let task = tokio::task::spawn_local(serve_from(source, port, shared, std::future::pending()));
    Flaked {
        _temp: temp,
        port,
        keys,
        clock,
        asked,
        task,
    }
}

/// Case 63 (X1, X2, T5), the first run: three errors in a row, then a connection. One
/// record for the three, one sleep of a second after each, and the loop does not end.
#[tokio::test(flavor = "local")]
async fn case_63_errors_of_accept_pause_the_server_for_a_second_each_and_are_logged_once() {
    captured::start();
    let server = flaky(63, &[true, true, true], UiLimits::default()).await;

    for failure in 1..=3_u64 {
        until("the listener to be asked again", || {
            server.asked.get() == failure as usize
        })
        .await;
        // The pause: one sleep, a second after the failure, and no further `accept`.
        settle().await;
        assert_eq!(server.asked.get(), failure as usize);
        assert_eq!(server.clock.pending_sleeps(), 1);
        assert_eq!(server.clock.next_deadline(), Some(after(failure)));
        assert!(!server.task.is_finished());
        server.clock.advance(ACCEPT_PAUSE);
    }

    // Only the first error of a row is logged.
    let record = format!(
        "cannot accept a connection on 127.0.0.1:{}: too many open files",
        server.port
    );
    assert_eq!(captured::at(Level::Warn), [record]);

    // A request that comes after the failures is answered.
    let answer = get(server.port, &server.page()).await;
    assert!(answer.starts_with(b"HTTP/1.1 200 OK\r\n"));
    assert!(server.asked.get() >= 4);
    assert!(!server.task.is_finished());
    assert_eq!(captured::at(Level::Warn).len(), 1);
    until("the connection to end", || {
        server.clock.pending_sleeps() == 0
    })
    .await;
}

/// Case 63 (X1, X2), the second run: an error while one connection is open, which then
/// ends. The pause ends at once, with the clock not moved, and an error after a successful
/// `accept` is logged again.
#[tokio::test(flavor = "local")]
async fn case_63_a_pause_after_an_error_of_accept_ends_when_a_connection_ends() {
    captured::start();
    let server = flaky(163, &[true, false, true], UiLimits::default()).await;
    until("the listener to be asked for its first connection", || {
        server.asked.get() == 1
    })
    .await;
    server.clock.advance(ACCEPT_PAUSE);

    // The second call gives a connection, which sends nothing; the third fails.
    let held = connect(server.port).await;
    until(
        "the connection to be accepted and the third call to fail",
        || server.asked.get() >= 3 && server.clock.pending_sleeps() == 2,
    )
    .await;
    let asked = server.asked.get();
    settle().await;
    assert_eq!(server.asked.get(), asked);
    // The sleep of the pause, a second after the failure at `after(1)`, and the sleep of
    // the request of the open connection.
    assert_eq!(server.clock.pending_sleeps(), 2);
    assert_eq!(server.clock.next_deadline(), Some(after(2)));
    assert_eq!(captured::at(Level::Warn).len(), 2);

    // The connection ends: `accept` is called again at once, and no sleep is left.
    drop(held);
    until("the listener to be asked a fourth time", || {
        server.asked.get() > asked
    })
    .await;
    assert_eq!(server.clock.now(), after(1));
    until(
        "the sleeps of the pause and of the connection to end",
        || server.clock.pending_sleeps() == 0,
    )
    .await;
    let answer = get(server.port, &server.page()).await;
    assert!(answer.starts_with(b"HTTP/1.1 200 OK\r\n"));
    assert!(!server.task.is_finished());
}

/// N4, the fault that acceptance case 42 cannot hold: while as many connections are open as
/// the limit says, the source is not asked for another one, whatever the log says.
#[tokio::test(flavor = "local")]
async fn the_source_is_not_asked_for_a_connection_beyond_the_limit() {
    captured::start();
    let limits = UiLimits {
        max_connections: 2,
        ..UiLimits::default()
    };
    let server = flaky(142, &[], limits).await;

    // Two connections that send nothing: each is open and holds the sleep of its request.
    let first = connect(server.port).await;
    let second = connect(server.port).await;
    until("two connections to be accepted", || {
        server.clock.pending_sleeps() == 2
    })
    .await;
    let limit = "the limit of 2 open connections is reached, further connections wait";
    assert_eq!(captured::at(Level::Warn), [limit]);

    // The third connection waits in the queue of the listener: the source is not asked, so
    // nothing reads its request and no third sleep appears.
    let third = connect(server.port).await;
    send(&third, &get_bytes(server.port, &server.page())).await;
    let asked = server.asked.get();
    settle().await;
    assert_eq!(server.asked.get(), asked);
    assert_eq!(server.clock.pending_sleeps(), 2);

    // One of the two goes: there is room, and the third is served.
    drop(first);
    let answer = rest(&third).await;
    assert!(answer.starts_with(b"HTTP/1.1 200 OK\r\n"));
    assert!(server.asked.get() > asked);
    drop(second);
    until("every connection to end", || {
        server.clock.pending_sleeps() == 0
    })
    .await;
    // Two were open, then one, which is half the limit, then two again: the limit was
    // reached a second time after the number had been at most half of it.
    assert_eq!(captured::at(Level::Warn), [limit, limit]);
}

/// 5.1: a limit of 0 is taken as 1.
#[tokio::test(flavor = "local")]
async fn a_limit_of_no_connection_is_a_limit_of_one() {
    captured::start();
    let limits = UiLimits {
        max_connections: 0,
        ..UiLimits::default()
    };
    let server = flaky(143, &[], limits).await;

    let first = connect(server.port).await;
    until("the first connection to be accepted", || {
        server.clock.pending_sleeps() == 1
    })
    .await;
    let second = connect(server.port).await;
    send(&second, &get_bytes(server.port, &server.page())).await;
    let asked = server.asked.get();
    settle().await;
    assert_eq!(server.asked.get(), asked);
    assert_eq!(
        captured::at(Level::Warn),
        ["the limit of 1 open connections is reached, further connections wait"]
    );

    drop(first);
    assert!(rest(&second).await.starts_with(b"HTTP/1.1 200 OK\r\n"));
}

/// Z2, Z3: a stop ends the loop at once, with a connection open, and leaves no sleep.
#[tokio::test(flavor = "local")]
async fn a_stop_closes_an_open_connection_and_leaves_no_sleep() {
    let temp = tempfile::tempdir().unwrap();
    let (listener, port) = listen(0).await.unwrap();
    let keys = Keys::from_entropy(entropy(145));
    let clock = ManualClock::new(t0());
    let shared = shared_for(&temp, &clock, &keys, port, UiLimits::default());
    let stop = Rc::new(tokio::sync::Notify::new());
    let stopped = Rc::clone(&stop);
    let task = tokio::task::spawn_local(async move {
        serve_from(listener, port, shared, stopped.notified()).await;
    });

    let held = connect(port).await;
    until("the connection to be accepted", || {
        clock.pending_sleeps() == 1
    })
    .await;
    stop.notify_one();
    super::bounded("the serving loop to end", task)
        .await
        .unwrap();
    assert_eq!(clock.pending_sleeps(), 0);
    assert!(rest(&held).await.is_empty());
    super::assert_port_gone(port, keys.session()).await;
}

/// A request body of a test: it gives its frames one by one and says how far it was read.
struct Frames {
    frames: VecDeque<Result<Bytes, std::io::Error>>,
    /// The frames that were taken.
    taken: Rc<Cell<usize>>,
    /// Whether the end of the body was reached.
    ended: Rc<Cell<bool>>,
}

impl Body for Frames {
    type Data = Bytes;
    type Error = std::io::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        _context: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, std::io::Error>>> {
        match self.frames.pop_front() {
            Some(frame) => {
                self.taken.set(self.taken.get() + 1);
                Poll::Ready(Some(frame.map(Frame::data)))
            }
            None => {
                self.ended.set(true);
                Poll::Ready(None)
            }
        }
    }
}

/// A request with a body of these frames, and the two readings of the body.
fn request(
    method: &str,
    target: &str,
    host: &str,
    frames: Vec<Result<Bytes, std::io::Error>>,
) -> (Request<Frames>, Rc<Cell<usize>>, Rc<Cell<bool>>) {
    let taken = Rc::new(Cell::new(0));
    let ended = Rc::new(Cell::new(false));
    let body = Frames {
        frames: frames.into(),
        taken: Rc::clone(&taken),
        ended: Rc::clone(&ended),
    };
    let request = Request::builder()
        .method(method)
        .uri(target)
        .header("host", host)
        .body(body)
        .unwrap();
    (request, taken, ended)
}

/// The body of an answer.
async fn body_of(answer: crate::answer::Answer) -> Vec<u8> {
    use http_body_util::BodyExt;
    let collected: Result<_, Infallible> = answer.into_body().collect().await;
    match collected {
        Ok(body) => body.to_bytes().to_vec(),
        Err(never) => match never {},
    }
}

/// B1, the fault that acceptance case 7 cannot hold on every system: whatever the head
/// decides, the body is read first, to its end or to the first byte beyond the limit, and
/// only then is there an answer. T2, T4: the sleep of the request is replaced by the sleep
/// of the answer.
#[tokio::test(flavor = "local")]
async fn a_request_is_answered_only_after_its_body_was_read() {
    let temp = tempfile::tempdir().unwrap();
    let keys = Keys::from_entropy(entropy(107));
    let clock = ManualClock::new(t0());
    let shared = shared_for(&temp, &clock, &keys, 1, UiLimits::default());
    let chunk = || Ok(Bytes::from(vec![b' '; 65_536]));
    let limit_of_request = || RefCell::new(Some(clock.sleep_until(after(30))));

    // A request that the `Host` check refuses, with a body of three frames: all three are
    // read, to the end, before the refusal exists.
    let limit = limit_of_request();
    let (refused, taken, ended) =
        request("POST", "/", "example.com", vec![chunk(), chunk(), chunk()]);
    let answer = respond(&shared, &limit, refused).await.unwrap();
    assert_eq!(answer.status(), StatusCode::FORBIDDEN);
    assert_eq!((taken.get(), ended.get()), (3, true));
    assert_eq!(body_of(answer).await, HOST_TEXT.as_bytes());
    // The one sleep of the connection is now that of the answer, counted from its moment.
    assert_eq!(clock.pending_sleeps(), 1);
    assert_eq!(clock.next_deadline(), Some(after(30)));
    drop(limit);

    // A request without a key whose body is beyond the limit: sixteen frames are exactly
    // `MAX_REQUEST_BYTES`, the seventeenth holds the first byte beyond it, and no further
    // frame is read.
    assert_eq!(16 * 65_536, MAX_REQUEST_BYTES);
    clock.advance(pero_contracts::Duration::from_secs(5));
    let limit = limit_of_request();
    let (long, taken, ended) = request(
        "POST",
        "/v1/daemon_status",
        "127.0.0.1",
        (0..20).map(|_| chunk()).collect(),
    );
    let answer = respond(&shared, &limit, long).await.unwrap();
    assert_eq!(answer.status(), StatusCode::FORBIDDEN);
    assert_eq!((taken.get(), ended.get()), (17, false));
    assert_eq!(body_of(answer).await, KEY_TEXT.as_bytes());
    assert_eq!(clock.pending_sleeps(), 1);
    assert_eq!(clock.next_deadline(), Some(after(35)));

    // A command that `pero ui` refuses itself, with a body beyond the limit: the read-only
    // rule answers, after the same seventeen frames (F9).
    let limit = limit_of_request();
    let target = format!("/{}/api/v1/run_start", keys.session());
    let (changing, taken, _) = request(
        "POST",
        &target,
        "127.0.0.1",
        (0..20).map(|_| chunk()).collect(),
    );
    let answer = respond(&shared, &limit, changing).await.unwrap();
    assert_eq!(answer.status(), StatusCode::FORBIDDEN);
    assert_eq!(taken.get(), 17);
    assert!(
        body_of(answer)
            .await
            .starts_with(b"{\"error\":{\"code\":\"forbidden\"")
    );

    // A read-only command with a body beyond the limit is not forwarded (F4).
    let limit = limit_of_request();
    let target = format!("/{}/api/v1/daemon_status", keys.session());
    let (large, taken, _) = request(
        "POST",
        &target,
        "127.0.0.1",
        (0..20).map(|_| chunk()).collect(),
    );
    let answer = respond(&shared, &limit, large).await.unwrap();
    assert_eq!(answer.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(taken.get(), 17);
    assert_eq!(
        body_of(answer).await,
        br#"{"error":{"code":"too_large","message":"the request of daemon_status has more than 1048576 bytes"}}"#
    );
}

/// M2, G5: a body that breaks is no request. There is no answer, the sleep of the request
/// stays, and the link key is not spent: the next whole `GET` of the link is redirected.
#[tokio::test(flavor = "local")]
async fn a_request_whose_body_breaks_spends_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let keys = Keys::from_entropy(entropy(109));
    let clock = ManualClock::new(t0());
    let shared = shared_for(&temp, &clock, &keys, 1, UiLimits::default());
    let link = format!("/{}", keys.link());

    let limit = RefCell::new(Some(clock.sleep_until(after(30))));
    let broken = vec![
        Ok(Bytes::from_static(b"ab")),
        Err(std::io::Error::other("the body ended early")),
    ];
    let (cut, taken, _) = request("GET", &link, "127.0.0.1", broken);
    assert!(respond(&shared, &limit, cut).await.is_err());
    assert_eq!(taken.get(), 2);
    assert!(limit.borrow().is_some());
    assert_eq!(clock.next_deadline(), Some(after(30)));

    let (whole, _, _) = request("GET", &link, "127.0.0.1", Vec::new());
    let answer = respond(&shared, &limit, whole).await.unwrap();
    assert_eq!(answer.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        answer.headers().get("location").unwrap(),
        &format!("/{}/", keys.session())
    );

    let (again, _, _) = request("GET", &link, "127.0.0.1", Vec::new());
    let answer = respond(&shared, &limit, again).await.unwrap();
    assert_eq!(answer.status(), StatusCode::FORBIDDEN);
}

/// L4, D15: no record of a request holds its key, its target, a header value or its body.
#[tokio::test(flavor = "local")]
async fn no_record_holds_anything_of_a_request() {
    captured::start();
    let temp = tempfile::tempdir().unwrap();
    let keys = Keys::from_entropy(entropy(147));
    let clock = ManualClock::new(t0());
    let shared = shared_for(&temp, &clock, &keys, 49_147, UiLimits::default());
    let limit = RefCell::new(None);
    let body = || vec![Ok(Bytes::from_static(b"body-147"))];

    let link = format!("/{}", keys.link());
    let api = format!("/{}/api/v1/daemon_status", keys.session());
    for (method, target, host) in [
        ("GET", link.as_str(), "127.0.0.1"),
        ("GET", link.as_str(), "127.0.0.1"),
        ("GET", "/wrong-147", "127.0.0.1"),
        ("GET", "/", "host-147.example"),
        // Nothing listens at the socket: the forward fails.
        ("POST", api.as_str(), "127.0.0.1"),
    ] {
        let (asked, _, _) = request(method, target, host, body());
        respond(&shared, &limit, asked).await.unwrap();
    }

    let records = captured::all();
    assert!(records.len() >= 4, "{records:?}");
    for record in &records {
        for secret in [
            keys.link(),
            keys.session(),
            "wrong-147",
            "host-147",
            "body-147",
        ] {
            assert!(!record.contains(secret), "{record}");
        }
    }
    assert_eq!(captured::at(Level::Warn).len(), 1);
    assert!(captured::at(Level::Warn)[0].contains("127.0.0.1:49147"));
}
