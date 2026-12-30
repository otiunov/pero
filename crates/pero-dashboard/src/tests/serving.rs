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

use crate::answer::{HOST_TEXT, KEY_TEXT, METHOD_TEXT, ORIGIN_TEXT, PAGE_TEXT};
use crate::connection::{Read, read_body, respond};
use crate::keys::Keys;
use crate::serving::{ACCEPT_PAUSE, MAX_HEAD_BYTES, Source, UiLimits, listen, serve_from};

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

/// Twenty frames of 65 536 bytes: the seventeenth holds the first byte beyond the limit.
fn long_body() -> Vec<Result<Bytes, std::io::Error>> {
    (0..20)
        .map(|_| Ok(Bytes::from(vec![b' '; 65_536])))
        .collect()
}

/// A request of the test below and its answer: the method, the target, an `Origin` or none,
/// the status, and the body.
type Asked<'a> = (&'a str, &'a str, Option<&'a str>, u16, &'a [u8]);

/// B1 for the kinds of answer that the test above does not send: an `Origin` refusal, a
/// page, no such page, a page with another method, the link with another method, the link,
/// the spent link and an error of the route. Each is answered after exactly seventeen of
/// twenty frames, never before the body was read and never after reading on. P3 to P5 and
/// H1 next to it: what each answer is.
#[tokio::test(flavor = "local")]
async fn every_kind_of_answer_waits_for_the_body() {
    let temp = tempfile::tempdir().unwrap();
    let keys = Keys::from_entropy(entropy(108));
    let clock = ManualClock::new(t0());
    let shared = shared_for(&temp, &clock, &keys, 1, UiLimits::default());
    let (link, session) = (keys.link(), keys.session());
    let index = crate::pages::page("").unwrap();

    let page = format!("/{session}/");
    let missing = format!("/{session}/nope");
    let entry = format!("/{link}");
    let unknown = format!("/{session}/api/v1/nope");
    let not_post = format!("/{session}/api/v1/daemon_status");
    let asked: [Asked<'_>; 10] = [
        (
            "POST",
            &page,
            Some("http://example.com"),
            403,
            ORIGIN_TEXT.as_bytes(),
        ),
        ("GET", &page, None, 200, index.bytes),
        ("GET", &missing, None, 404, PAGE_TEXT.as_bytes()),
        ("POST", &missing, None, 404, PAGE_TEXT.as_bytes()),
        ("POST", &page, None, 405, METHOD_TEXT.as_bytes()),
        ("HEAD", &page, None, 405, METHOD_TEXT.as_bytes()),
        ("POST", &entry, None, 405, METHOD_TEXT.as_bytes()),
        ("GET", &entry, None, 303, b""),
        ("GET", &entry, None, 403, KEY_TEXT.as_bytes()),
        ("POST", &unknown, None, 404, b""),
    ];
    for (method, target, origin, status, body) in asked {
        let what = format!("{method} {target} with the origin {origin:?}");
        let limit = RefCell::new(None);
        let (mut request, taken, ended) = request(method, target, "127.0.0.1", long_body());
        if let Some(origin) = origin {
            request
                .headers_mut()
                .insert("origin", origin.parse().unwrap());
        }
        let answer = respond(&shared, &limit, request).await.unwrap();
        assert_eq!((taken.get(), ended.get()), (17, false), "{what}");
        assert_eq!(answer.status().as_u16(), status, "{what}");
        // H1: the four headers of every answer, and the length of the body.
        let header = |name: &str| {
            answer
                .headers()
                .get(name)
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned()
        };
        assert_eq!(header("cache-control"), "no-store", "{what}");
        assert_eq!(header("x-content-type-options"), "nosniff", "{what}");
        assert_eq!(header("referrer-policy"), "same-origin", "{what}");
        assert!(header("content-security-policy").starts_with("default-src 'self'; "));
        let length = header("content-length");
        assert_eq!(
            answer.headers().contains_key("allow"),
            status == 405,
            "{what}"
        );
        assert_eq!(
            answer.headers().contains_key("location"),
            status == 303,
            "{what}"
        );
        let sent = body_of(answer).await;
        assert_eq!(length, sent.len().to_string(), "{what}");
        if !target.contains("/api/") {
            assert_eq!(sent, body, "{what}");
        }
    }

    // A command with another method: the route answers, with `Allow: POST`.
    let limit = RefCell::new(None);
    let (request, taken, _) = request("GET", &not_post, "127.0.0.1", long_body());
    let answer = respond(&shared, &limit, request).await.unwrap();
    assert_eq!(taken.get(), 17);
    assert_eq!(answer.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(answer.headers().get("allow").unwrap(), "POST");
}

/// N5: the bytes of a body are kept only when the caller says so; a body that is not
/// forwarded is dropped as it is read. And B1: the reading stops at the first byte beyond
/// the limit, also when nothing is kept.
#[tokio::test(flavor = "local")]
async fn a_body_is_kept_only_when_it_is_asked_for() {
    let frames = || -> Vec<Result<Bytes, std::io::Error>> {
        vec![
            Ok(Bytes::from_static(b"ab")),
            Ok(Bytes::from_static(b"cde")),
        ]
    };
    let (dropped, taken, ended) = request("POST", "/", "127.0.0.1", frames());
    match read_body(dropped.into_body(), false).await.unwrap() {
        Read::Whole(kept) => assert!(kept.is_empty() && kept.capacity() == 0),
        Read::TooLong => panic!("five bytes are not too long"),
    }
    assert_eq!((taken.get(), ended.get()), (2, true));

    let (kept, _, _) = request("POST", "/", "127.0.0.1", frames());
    assert!(matches!(
        read_body(kept.into_body(), true).await.unwrap(),
        Read::Whole(kept) if kept == b"abcde"
    ));

    for keep in [false, true] {
        let (long, taken, ended) = request("POST", "/", "127.0.0.1", long_body());
        assert!(matches!(
            read_body(long.into_body(), keep).await.unwrap(),
            Read::TooLong
        ));
        assert_eq!((taken.get(), ended.get()), (17, false));
    }
}

/// N4, the second half: reaching the limit is logged once, and again only after the number
/// of open connections has been at most half the limit.
#[tokio::test(flavor = "local")]
async fn reaching_the_limit_is_logged_again_only_after_half_of_it_was_free() {
    captured::start();
    let limits = UiLimits {
        max_connections: 4,
        ..UiLimits::default()
    };
    let server = flaky(144, &[], limits).await;
    let clock = server.clock.clone();
    // A connection that sends nothing is open and holds the one sleep of its request, so
    // the number of sleeps is the number of open connections.
    let warnings = || captured::at(Level::Warn).len();

    let mut open = Vec::new();
    for _ in 0..4 {
        open.push(connect(server.port).await);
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
    open.push(connect(server.port).await);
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
    open.push(connect(server.port).await);
    open.push(connect(server.port).await);
    until("four connections to hold a sleep a third time", || {
        clock.pending_sleeps() == 4
    })
    .await;
    assert_eq!(
        captured::at(Level::Warn),
        ["the limit of 4 open connections is reached, further connections wait"; 2]
    );
}

/// Z1: `shutdown` is looked at before the first connection is asked for. With a stop that
/// is complete at the call the source is never asked, in any of many runs: a loop that
/// looked at its waits in a random order would ask in some of them.
#[tokio::test(flavor = "local")]
async fn a_stop_that_is_complete_is_found_before_the_source_is_asked() {
    for run in 0..64_u8 {
        let temp = tempfile::tempdir().unwrap();
        let (inner, port) = listen(0).await.unwrap();
        let keys = Keys::from_entropy(entropy(run));
        let clock = ManualClock::new(t0());
        // A connection waits in the queue of the listener: an `accept` would have it.
        let waiting = connect(port).await;
        let asked = Rc::new(Cell::new(0));
        let source = Flaky {
            inner,
            plan: RefCell::new(VecDeque::new()),
            asked: Rc::clone(&asked),
        };
        let shared = shared_for(&temp, &clock, &keys, port, UiLimits::default());
        super::bounded(
            "the serving loop to end",
            serve_from(source, port, shared, std::future::ready(())),
        )
        .await;
        assert_eq!(asked.get(), 0, "run {run}");
        assert_eq!(clock.pending_sleeps(), 0, "run {run}");
        drop(waiting);
    }
}

/// Z3: when the loop returns, the task of an open connection has ended, not only been told
/// to end: nothing but the test holds what the connections share, and no sleep is left.
#[tokio::test(flavor = "local")]
async fn when_the_loop_returns_no_task_of_a_connection_is_left() {
    let temp = tempfile::tempdir().unwrap();
    let (listener, port) = listen(0).await.unwrap();
    let keys = Keys::from_entropy(entropy(146));
    let clock = ManualClock::new(t0());
    let shared = shared_for(&temp, &clock, &keys, port, UiLimits::default());

    // Two connections that send nothing; the stop completes once both are open. The loop
    // runs in the task of the test, so the assertions come right after its return, before
    // the runtime has run anything else.
    let first = connect(port).await;
    let second = connect(port).await;
    let shutdown = until("two connections to be accepted", || {
        clock.pending_sleeps() == 2
    });
    super::bounded(
        "the serving loop to end",
        serve_from(listener, port, Rc::clone(&shared), shutdown),
    )
    .await;
    assert_eq!(Rc::strong_count(&shared), 1);
    assert_eq!(clock.pending_sleeps(), 0);
    assert!(rest(&first).await.is_empty());
    assert!(rest(&second).await.is_empty());
}

/// T1, M1: the request of a connection has `request_timeout` from the moment it was
/// accepted, whatever the answer time is; and a head just below `MAX_HEAD_BYTES` is a
/// request, while one beyond it is none.
#[tokio::test(flavor = "local")]
async fn a_connection_has_the_request_time_and_a_head_below_the_limit_is_served() {
    let limits = UiLimits {
        max_connections: 4,
        request_timeout: pero_contracts::Duration::from_secs(7),
        answer_timeout: pero_contracts::Duration::from_secs(20),
    };
    let server = flaky(141, &[], limits).await;

    let silent = connect(server.port).await;
    until("the connection to be accepted", || {
        server.clock.pending_sleeps() == 1
    })
    .await;
    assert_eq!(server.clock.next_deadline(), Some(after(7)));
    server.clock.advance(pero_contracts::Duration::from_secs(7));
    assert!(rest(&silent).await.is_empty());

    let head = |fill: usize| {
        let start = format!(
            "GET {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nX-Fill: ",
            server.page(),
            server.port
        );
        let mut bytes = start.into_bytes();
        let rest = fill - bytes.len() - 4;
        bytes.extend(std::iter::repeat_n(b'a', rest));
        bytes.extend_from_slice(b"\r\n\r\n");
        assert_eq!(bytes.len(), fill);
        bytes
    };
    // 16 000 bytes of head, which is below the 16 384 of the limit and far above half.
    const { assert!(MAX_HEAD_BYTES > 16_000 && MAX_HEAD_BYTES / 2 < 16_000) };
    let stream = connect(server.port).await;
    send(&stream, &head(16_000)).await;
    assert!(rest(&stream).await.starts_with(b"HTTP/1.1 200 OK\r\n"));

    // 20 000 bytes of head: no page, whatever `hyper` answers by itself.
    let stream = connect(server.port).await;
    let _ = stream.try_write(&head(20_000));
    assert!(!rest(&stream).await.starts_with(b"HTTP/1.1 200"));
}

/// A stand-in for the daemon on the socket of the client: it takes one connection, reads
/// the head of the request, says so, waits for the release and writes these bytes.
async fn daemon_once(
    listener: &tokio::net::UnixListener,
    received: &RefCell<Option<Vec<u8>>>,
    release: &tokio::sync::Notify,
    answer: &[u8],
) {
    let (stream, _) = listener.accept().await.unwrap();
    let mut head = Vec::new();
    let mut chunk = [0_u8; 4096];
    while !head.windows(4).any(|window| window == b"\r\n\r\n") {
        stream.readable().await.unwrap();
        match stream.try_read(&mut chunk) {
            Ok(0) => panic!("the request of the forward ended early"),
            Ok(count) => head.extend_from_slice(&chunk[..count]),
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(error) => panic!("cannot read the request of the forward: {error}"),
        }
    }
    received.replace(Some(head));
    release.notified().await;
    let mut left = answer;
    while !left.is_empty() {
        stream.writable().await.unwrap();
        match stream.try_write(left) {
            Ok(count) => left = &left[count..],
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(error) => panic!("cannot write the answer of the stand-in: {error}"),
        }
    }
}

/// F5 to F8, T2 to T4 around a forward: the daemon gets the target without the key and
/// nothing of the browser; while it works the connection holds no sleep; a status from 200
/// to 599 passes, 600 does not; and the answer time is `answer_timeout`, counted from the
/// moment the answer is ready.
#[tokio::test(flavor = "local")]
async fn a_forward_holds_no_sleep_and_passes_only_a_status_from_200_to_599() {
    captured::start();
    let temp = tempfile::tempdir().unwrap();
    let keys = Keys::from_entropy(entropy(149));
    let clock = ManualClock::new(t0());
    let limits = UiLimits {
        max_connections: 4,
        request_timeout: pero_contracts::Duration::from_secs(7),
        answer_timeout: pero_contracts::Duration::from_secs(20),
    };
    let shared = shared_for(&temp, &clock, &keys, 1, limits);
    let target = format!("/{}/api/v1/daemon_status", keys.session());
    let ask = || {
        let (mut asked, _, _) = request(
            "POST",
            &target,
            "127.0.0.1",
            vec![Ok(Bytes::from_static(b"{\"case\":149}"))],
        );
        asked
            .headers_mut()
            .insert("cookie", "cookie-149".parse().unwrap());
        asked
    };

    // F8: nothing listens at the socket. The answer names the cause.
    let limit = RefCell::new(None);
    let answer = respond(&shared, &limit, ask()).await.unwrap();
    assert_eq!(answer.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = String::from_utf8(body_of(answer).await).unwrap();
    let start = format!(
        "{{\"error\":{{\"code\":\"unavailable\",\"message\":\"cannot connect to the daemon on the socket {}: ",
        temp.path().join("pero.sock").display()
    );
    assert!(body.starts_with(&start), "{body}");
    assert!(body.len() > start.len() + 4, "{body}");
    drop(limit);

    let listener = tokio::net::UnixListener::bind(temp.path().join("pero.sock")).unwrap();
    let internal = br#"{"error":{"code":"internal","message":"the daemon answered daemon_status with the status 600, which is not from 200 to 599"}}"#;
    let cases: [(&str, u16, &[u8]); 4] = [
        ("200 OK", 200, b"xy"),
        ("599 X", 599, b"xy"),
        ("600 X", 500, internal),
        ("999 X", 500, b""),
    ];
    for (line, status, body) in cases {
        let sent =
            format!("HTTP/1.1 {line}\r\ncontent-type: text/html\r\ncontent-length: 2\r\n\r\nxy");
        let received = RefCell::new(None);
        let release = tokio::sync::Notify::new();
        let start = clock.now();
        // The sleep of the request, which `respond` drops before it forwards (T2).
        let limit = RefCell::new(Some(
            clock.sleep_until(start.saturating_add(pero_contracts::Duration::from_secs(7))),
        ));
        let driver = async {
            until("the stand-in to have the request", || {
                received.borrow().is_some()
            })
            .await;
            // T3: the forward runs, and the connection holds no sleep.
            assert_eq!(clock.pending_sleeps(), 0, "{line}");
            assert!(limit.borrow().is_none(), "{line}");
            clock.advance(pero_contracts::Duration::from_secs(100));
            release.notify_one();
        };
        let (answer, (), ()) = tokio::join!(
            respond(&shared, &limit, ask()),
            daemon_once(&listener, &received, &release, sent.as_bytes()),
            driver,
        );
        let answer = answer.unwrap();

        // F5: the target without the key, the three headers of the client, nothing else.
        let head = String::from_utf8(received.take().unwrap()).unwrap();
        assert!(
            head.starts_with("POST /v1/daemon_status HTTP/1.1\r\n"),
            "{head}"
        );
        assert!(
            !head.contains(keys.session()) && !head.contains("cookie"),
            "{head}"
        );
        assert_eq!(head.matches("\r\n").count(), 5, "{head}");

        // F6, F7.
        assert_eq!(answer.status().as_u16(), status, "{line}");
        assert_eq!(
            answer.headers().get("content-type").unwrap(),
            "application/json"
        );
        let got = body_of(answer).await;
        if !body.is_empty() {
            assert_eq!(got, body, "{line}");
        }

        // T4: the answer time, from the moment the answer was ready.
        assert_eq!(clock.pending_sleeps(), 1, "{line}");
        let ready = start.saturating_add(pero_contracts::Duration::from_secs(100));
        assert_eq!(
            clock.next_deadline(),
            Some(ready.saturating_add(pero_contracts::Duration::from_secs(20))),
            "{line}"
        );
    }

    // 5.3: a status outside 200 to 599 is logged, with the name of the command and the
    // status and nothing of the request.
    assert_eq!(
        captured::at(Level::Warn),
        [
            "the daemon answered daemon_status with the status 600, which is not from 200 to 599",
            "the daemon answered daemon_status with the status 999, which is not from 200 to 599",
        ]
    );
}
