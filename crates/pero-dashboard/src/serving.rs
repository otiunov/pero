//! The command and the one task that accepts connections: the listener on the loopback
//! address, the printed link, the limit on open connections, the errors of `accept` and the
//! stop (specification, C1 to C8, N2, N4, X1, X2, Z1 to Z3 and L1).

use std::cell::Cell;
use std::future::{Future, poll_fn};
use std::net::Ipv4Addr;
use std::pin::pin;
use std::rc::Rc;
use std::task::Poll;

use pero_api::client::Client;
use pero_contracts::{Duration, SharedClock, Sleep};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;
use tokio::task::JoinSet;

use crate::connection::{Shared, connection};
use crate::keys::{ENTROPY_BYTES, Keys, Link};
use crate::pages::pages_built;

/// The arguments of `pero ui`.
#[derive(Debug, Clone, clap::Args)]
pub struct UiArgs {
    /// The port on 127.0.0.1 to serve on; 0 lets the system choose a free one, which is safer: a fixed port shares with the dashboard what earlier programs on it left in the browser.
    #[arg(long, default_value_t = 0, value_name = "PORT")]
    pub port: u16,
}

/// The most connections that are open at one time.
pub const MAX_CONNECTIONS: usize = 32;
/// The most bytes of the head of a request: the request line and the headers.
pub const MAX_HEAD_BYTES: usize = 16_384;
/// How long a connection has for its request, from the moment it is accepted.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// How long a client has to take an answer, from the moment the answer is ready.
pub const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
/// How long the server waits after an error of `accept`, unless a connection ends first.
pub const ACCEPT_PAUSE: Duration = Duration::from_secs(1);

/// The limits of one `ui`. A `max_connections` of 0 is taken as 1. A time limit of zero is a
/// limit that has passed when it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiLimits {
    /// The most connections that are open at one time.
    pub max_connections: usize,
    /// How long a connection has for its request, from the moment it is accepted.
    pub request_timeout: Duration,
    /// How long a client has to take an answer, from the moment the answer is ready.
    pub answer_timeout: Duration,
}

/// `MAX_CONNECTIONS`, `REQUEST_TIMEOUT` and `ANSWER_TIMEOUT`.
impl Default for UiLimits {
    fn default() -> UiLimits {
        UiLimits {
            max_connections: MAX_CONNECTIONS,
            request_timeout: REQUEST_TIMEOUT,
            answer_timeout: ANSWER_TIMEOUT,
        }
    }
}

/// Why `ui` did not serve.
#[derive(Debug, thiserror::Error)]
pub enum UiError {
    /// The listener could not be bound.
    #[error("cannot listen on 127.0.0.1:{port}")]
    Bind {
        /// The port that was asked for.
        port: u16,
        /// The error of the system.
        #[source]
        source: std::io::Error,
    },
    /// The link could not be written.
    #[error("cannot write the link of the dashboard")]
    Output(#[source] std::io::Error),
}

/// Binds the one listener of `ui` (C1): the loopback address, given as an address so that no
/// name is looked up, and this port; with the port 0 the system chooses a free one. Returns
/// the listener and the port it has.
pub(crate) async fn listen(port: u16) -> Result<(TcpListener, u16), UiError> {
    let bind = |source| UiError::Bind { port, source };
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
        .await
        .map_err(bind)?;
    let bound = listener.local_addr().map_err(bind)?.port();
    Ok((listener, bound))
}

/// Serves the dashboard on 127.0.0.1 until `shutdown` completes.
///
/// It binds one listener, writes the one line `http://127.0.0.1:<port>/<link key>` to `out`
/// and then serves: the pages, and the read-only commands, which it forwards to the daemon
/// through `client`. It does not look for the daemon when it starts. `entropy` gives the
/// two keys and nothing else.
///
/// Called on a `tokio::runtime::LocalRuntime`, or inside a `LocalSet`, with the I/O driver
/// on. It uses no timer of Tokio: every wait is a sleep of `clock`. It returns `Ok(())` when
/// `shutdown` has completed, without waiting for anything; it then holds no task, no sleep
/// and no connection, and the port is free.
pub async fn ui(
    args: UiArgs,
    client: &Client,
    clock: SharedClock,
    entropy: [u8; ENTROPY_BYTES],
    limits: UiLimits,
    shutdown: impl Future<Output = ()>,
    out: &mut dyn std::io::Write,
) -> Result<(), UiError> {
    let (listener, port) = listen(args.port).await?;
    let keys = Keys::from_entropy(entropy);

    // C3: the one line, handed over whole, and flushed before a connection is accepted. The
    // link key leaves the process here and nowhere else (K5). When the line cannot be
    // written, the listener is closed by the return (C4).
    let line = format!("http://127.0.0.1:{port}/{}\n", keys.link());
    out.write_all(line.as_bytes())
        .and_then(|()| out.flush())
        .map_err(UiError::Output)?;
    log::info!(
        "serving the dashboard on 127.0.0.1:{port} until this command is stopped; the link opens once, and it stays valid until it is opened or the command stops"
    );
    if !pages_built() {
        log::warn!(
            "the dashboard pages are not built into this binary: pero ui serves a page that says so"
        );
    }

    let shared = Rc::new(Shared {
        clock,
        limits,
        keys,
        link: Link::new(port),
        client: client.clone(),
    });
    serve_from(listener, port, shared, shutdown).await;
    Ok(())
}

/// Where the connections of a server come from. The listener is the one source of the
/// product; a test gives another one, to fail an `accept` and to count the calls.
pub(crate) trait Source {
    /// The next connection.
    async fn accept(&self) -> std::io::Result<TcpStream>;
}

impl Source for TcpListener {
    async fn accept(&self) -> std::io::Result<TcpStream> {
        TcpListener::accept(self).await.map(|(stream, _)| stream)
    }
}

/// The number of open connections, and the signal that one of them is no longer open.
struct Counts {
    /// `limits.max_connections`, at least 1.
    max: usize,
    /// The open connections (N4).
    open: Cell<usize>,
    /// Whether reaching the limit is logged: not again before the number of open connections
    /// has been at most half the limit.
    warn: Cell<bool>,
    /// Signalled when a connection is no longer open.
    freed: Notify,
}

/// One open connection. The task of the connection holds it until it ends.
pub(crate) struct Slot {
    counts: Rc<Counts>,
}

impl Slot {
    /// Counts one more open connection and logs when that reaches the limit.
    fn open(counts: &Rc<Counts>) -> Slot {
        let open = counts.open.get().saturating_add(1);
        counts.open.set(open);
        if open >= counts.max && counts.warn.replace(false) {
            log::warn!(
                "the limit of {} open connections is reached, further connections wait",
                counts.max
            );
        }
        Slot {
            counts: Rc::clone(counts),
        }
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let counts = &self.counts;
        let open = counts.open.get().saturating_sub(1);
        counts.open.set(open);
        if open <= counts.max / 2 {
            counts.warn.set(true);
        }
        counts.freed.notify_one();
    }
}

/// Completes when the sleep does. Without a sleep it never completes.
async fn due(sleep: &mut Option<Sleep>) {
    poll_fn(|context| match sleep.as_mut() {
        Some(sleep) => sleep.as_mut().poll(context),
        None => Poll::Pending,
    })
    .await;
}

/// Serves the connections of a source until `shutdown` completes. `port` is the port of the
/// listener, for the log. When it returns, every connection is closed, every forward that
/// had not returned is dropped, and the source, which is the listener, is closed (Z2, Z3).
pub(crate) async fn serve_from<S: Source>(
    source: S,
    port: u16,
    shared: Rc<Shared>,
    shutdown: impl Future<Output = ()>,
) {
    let counts = Rc::new(Counts {
        max: shared.limits.max_connections.max(1),
        open: Cell::new(0),
        warn: Cell::new(true),
        freed: Notify::new(),
    });
    let clock = shared.clock.clone();
    // A future of Tokio can report that it waits when the task has used up its budget for
    // one pass. `shutdown` is looked at without that budget, so a stop that has been asked
    // for is always found before the next connection is accepted (Z1).
    let mut shutdown = pin!(tokio::task::unconstrained(shutdown));
    // The tasks of the connections, one for each (N2). They end when this function returns.
    let mut connections = JoinSet::new();
    // The sleep after an error of `accept` (X2). It is the only sleep of this task, so a
    // server with no open connection and no such error holds none (L1).
    let mut pause: Option<Sleep> = None;
    // Whether the last answer of `accept` was an error (X1).
    let mut failing = false;

    loop {
        let room = counts.open.get() < counts.max;
        // In this order at every pass: `shutdown` is looked at before a connection is
        // accepted and before every wait (Z1).
        tokio::select! {
            biased;
            () = &mut shutdown => break,
            // A connection is no longer open: there may be room again, and a pause after an
            // error of `accept` is over.
            () = counts.freed.notified() => pause = None,
            () = due(&mut pause), if pause.is_some() => pause = None,
            accepted = source.accept(), if room && pause.is_none() => match accepted {
                Ok(stream) => {
                    failing = false;
                    let accepted = clock.now();
                    let slot = Slot::open(&counts);
                    connections.spawn_local(connection(
                        stream,
                        accepted,
                        Rc::clone(&shared),
                        slot,
                    ));
                }
                Err(error) => {
                    if !failing {
                        log::warn!("cannot accept a connection on 127.0.0.1:{port}: {error}");
                    }
                    failing = true;
                    let failed = clock.now();
                    pause = Some(clock.sleep_until(failed.saturating_add(ACCEPT_PAUSE)));
                }
            },
            // Collects the connections that have ended; no rule of the server hangs on it.
            Some(_) = connections.join_next() => {}
        }
    }
    drop(pause);

    // Every connection is closed at once, whatever it was doing, and with it its forward
    // (Z2). The tasks are waited for, so none is left when this returns (Z3); a task that
    // was ended this way has nothing left to wait for.
    connections.shutdown().await;
    // The listener is closed here: the port is free.
    drop(source);
}
