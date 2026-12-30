//! Unit tests of `pero-dashboard`: the cases of kind U of
//! `tasks/160-dashboard-ui-command/test-cases.md` (60 to 63 and 65 to 71), and three faults
//! that no acceptance case holds: an answer before the body is read, a server without the
//! limit of connections, and a listener on another address than the loopback address.
//!
//! No test waits for time: each waits for a future of its own process, and time is a
//! `ManualClock`. A wait of a helper is bounded by a count of passes and reads no time.
//! Every listener is bound to `127.0.0.1` with a port that the system chose, every
//! connection goes to such a listener of the same test, and every folder is a temporary one.

mod command;
mod embed;
mod gate;
mod keys;
mod serving;

use std::future::Future;
use std::io::ErrorKind;
use std::net::Ipv4Addr;
use std::rc::Rc;
use std::sync::Arc;

use pero_api::client::Client;
use pero_contracts::{Duration, ManualClock, SharedClock, Timestamp};
use tokio::net::TcpStream;

use crate::connection::Shared;
use crate::keys::{ENTROPY_BYTES, Keys, Link};
use crate::serving::UiLimits;

/// The time at which every clock of a test starts.
fn t0() -> Timestamp {
    "2026-12-25T03:00:00.000Z".parse().unwrap()
}

/// `t0()` and this many seconds.
fn after(seconds: u64) -> Timestamp {
    t0().checked_add(Duration::from_secs(seconds)).unwrap()
}

/// The clock as the server holds it. Its clones share one time.
fn shared_clock(clock: &ManualClock) -> SharedClock {
    Arc::new(clock.clone())
}

/// The random bytes of a test: byte `i` is `seed + 37 * i`, so no two tests share a key.
fn entropy(seed: u8) -> [u8; ENTROPY_BYTES] {
    let mut bytes = [0_u8; ENTROPY_BYTES];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = seed.wrapping_add(37_u8.wrapping_mul(index as u8));
    }
    bytes
}

/// What the connections of a server of a test share. The socket of its client is a path in
/// a temporary folder at which nothing listens.
fn shared_for(
    temp: &tempfile::TempDir,
    clock: &ManualClock,
    keys: &Keys,
    port: u16,
    limits: UiLimits,
) -> Rc<Shared> {
    Rc::new(Shared {
        clock: shared_clock(clock),
        limits,
        keys: keys.clone(),
        link: Link::new(port),
        client: Client::new(temp.path().join("pero.sock")),
    })
}

/// The number of passes after which a wait of a helper gives up. A pass is one
/// `tokio::task::yield_now().await`; no bound reads a time.
const MAX_PASSES: usize = 100_000;

/// The wait, or a panic that names what was waited for when the wait is not over after
/// `MAX_PASSES` passes. The wait is polled first in every pass.
async fn bounded<T>(what: &str, wait: impl Future<Output = T>) -> T {
    let passes = async {
        for _ in 0..MAX_PASSES {
            tokio::task::yield_now().await;
        }
    };
    tokio::select! {
        biased;
        value = wait => value,
        () = passes => panic!("gave up after {MAX_PASSES} passes waiting for {what}"),
    }
}

/// Lets the other tasks of the runtime run until the condition holds. It waits for no time:
/// every pass hands the thread to the tasks that are ready and to the events of the system.
async fn until(what: &str, mut condition: impl FnMut() -> bool) {
    for _ in 0..MAX_PASSES {
        if condition() {
            return;
        }
        tokio::task::yield_now().await;
    }
    assert!(
        condition(),
        "gave up after {MAX_PASSES} passes waiting for {what}"
    );
}

/// Lets every task that is ready run, a fixed number of passes. Used only before an
/// assertion that something has not happened, at a moment at which it cannot have happened.
async fn settle() {
    for _ in 0..50 {
        tokio::task::yield_now().await;
    }
}

/// A connection to `127.0.0.1` and this port.
async fn connect(port: u16) -> TcpStream {
    TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .unwrap()
}

/// Writes all the bytes on a connection of the test.
async fn send(stream: &TcpStream, mut bytes: &[u8]) {
    bounded("the peer to take the bytes of a connection", async {
        while !bytes.is_empty() {
            stream.writable().await.unwrap();
            match stream.try_write(bytes) {
                Ok(count) => bytes = &bytes[count..],
                Err(error) if error.kind() == ErrorKind::WouldBlock => {}
                Err(error) => panic!("cannot write to the connection: {error}"),
            }
        }
    })
    .await;
}

/// Reads a connection of the test until it ends, by its end or by an error of the system.
async fn rest(stream: &TcpStream) -> Vec<u8> {
    bounded("the end of a connection", async {
        let mut bytes = Vec::new();
        let mut chunk = vec![0_u8; 65_536];
        loop {
            if stream.readable().await.is_err() {
                return bytes;
            }
            match stream.try_read(&mut chunk) {
                Ok(0) => return bytes,
                Ok(count) => bytes.extend_from_slice(&chunk[..count]),
                Err(error) if error.kind() == ErrorKind::WouldBlock => {}
                Err(_) => return bytes,
            }
        }
    })
    .await
}

/// A `GET` of this target with the `Host` of the port, as bytes.
fn get_bytes(port: u16, target: &str) -> Vec<u8> {
    format!("GET {target} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n").into_bytes()
}

/// A `GET` on a connection of its own, and everything that comes back.
async fn get(port: u16, target: &str) -> Vec<u8> {
    let stream = connect(port).await;
    send(&stream, &get_bytes(port, target)).await;
    rest(&stream).await
}

/// "The port is gone" of the test cases: a connection to it is refused; or it is accepted,
/// because another program has bound the port since, and `GET /<session key>/` on it is not
/// answered with the status 200.
async fn assert_port_gone(port: u16, session: &str) {
    match TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await {
        Err(error) => assert_eq!(error.kind(), ErrorKind::ConnectionRefused, "{error}"),
        Ok(stream) => {
            let request = get_bytes(port, &format!("/{session}/"));
            // Another program may close at once: an error of the write says nothing.
            let _ = stream.try_write(&request);
            let answer = rest(&stream).await;
            assert!(
                !answer.starts_with(b"HTTP/1.1 200"),
                "the port {port} still serves the dashboard"
            );
        }
    }
}

/// An error with its causes, joined by `: `.
fn chain(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

/// The records of the log that the crate wrote on the thread of the test. A test of the
/// runtime `local` runs every task on its own thread, so each test sees its own records.
mod captured {
    use std::cell::RefCell;
    use std::sync::Once;

    use log::{Level, LevelFilter, Log, Metadata, Record};

    thread_local! {
        static RECORDS: RefCell<Vec<(Level, String)>> = const { RefCell::new(Vec::new()) };
    }

    struct Capture;

    impl Log for Capture {
        fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
            true
        }

        fn log(&self, record: &Record<'_>) {
            if record.target().starts_with("pero_dashboard") {
                RECORDS.with(|records| {
                    records
                        .borrow_mut()
                        .push((record.level(), record.args().to_string()));
                });
            }
        }

        fn flush(&self) {}
    }

    /// Starts to keep the records of this thread. Called first in a test that reads them.
    pub(super) fn start() {
        static INSTALL: Once = Once::new();
        INSTALL.call_once(|| {
            log::set_logger(&Capture).unwrap();
            log::set_max_level(LevelFilter::Debug);
        });
        RECORDS.with(|records| records.borrow_mut().clear());
    }

    /// The texts of the records of this thread at this level, in their order.
    pub(super) fn at(level: Level) -> Vec<String> {
        RECORDS.with(|records| {
            records
                .borrow()
                .iter()
                .filter(|(found, _)| *found == level)
                .map(|(_, text)| text.clone())
                .collect()
        })
    }

    /// Every record of this thread, at any level.
    pub(super) fn all() -> Vec<String> {
        RECORDS.with(|records| {
            records
                .borrow()
                .iter()
                .map(|(_, text)| text.clone())
                .collect()
        })
    }
}
