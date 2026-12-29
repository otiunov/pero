//! The one task that accepts connections: the check of the peer, the limit on open
//! connections, the errors of `accept` and the stop (150, statements I1, I4, N6, X1, X2 and
//! Z1 to Z6).

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::future::{Future, poll_fn};
use std::pin::pin;
use std::rc::Rc;
use std::task::Poll;

use pero_contracts::api::Caller;
use pero_contracts::{SharedClock, Sleep};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::Notify;
use tokio::task::{JoinHandle, JoinSet};

use super::connection::connection;
use super::socket::Door;
use super::{ACCEPT_PAUSE, Dispatch, Limits, Listener, SocketAccess};

/// Where the connections of a server come from. The socket is the one source of the
/// product; a test gives another one, to fail an `accept` or to hide the credentials of a
/// peer.
pub(crate) trait Source {
    /// The next connection.
    async fn accept(&self) -> std::io::Result<UnixStream>;

    /// The user id of the peer of a connection, as the system holds it for the connection.
    fn peer_uid(&self, stream: &UnixStream) -> std::io::Result<u32> {
        stream.peer_cred().map(|peer| peer.uid())
    }
}

impl Source for UnixListener {
    async fn accept(&self) -> std::io::Result<UnixStream> {
        UnixListener::accept(self).await.map(|(stream, _)| stream)
    }
}

/// Whether a peer with this user id may talk to a socket with this access that the user
/// `owner` bound (I4). The mode `0600` admits the owner and the user id 0, and so does this.
pub(crate) fn admits(access: SocketAccess, owner: u32, peer: u32) -> bool {
    match access {
        SocketAccess::Everyone => true,
        SocketAccess::Owner => peer == owner || peer == 0,
    }
}

/// What the task that accepts and the tasks of the connections and commands share.
pub(super) struct Shared {
    pub(super) clock: SharedClock,
    pub(super) limits: Limits,
    /// Set from the moment `serve` finds `shutdown` complete.
    pub(super) stopping: Cell<bool>,
    /// The calls of `dispatch` that have not returned, by a number of their own.
    commands: RefCell<BTreeMap<u64, Running>>,
    next_command: Cell<u64>,
}

/// A call of `dispatch` that has not returned.
struct Running {
    /// The name of the command.
    name: &'static str,
    task: JoinHandle<()>,
}

/// The numbers of connections, and the signal that one of them is no longer open.
struct Counts {
    /// `limits.max_connections`, at least 1.
    max: usize,
    /// The open connections (N6).
    open: Cell<usize>,
    /// The busy connections (Z3).
    busy: Cell<usize>,
    /// Whether reaching the limit is logged: not again before the number of open connections
    /// has been at most half the limit.
    warn: Cell<bool>,
    /// Signalled when a connection is no longer open.
    freed: Notify,
}

/// One open connection. The task of the connection holds it, and so does the task of its
/// command: the connection is open until both have let go.
#[derive(Clone)]
pub(super) struct Slot {
    held: Rc<Held>,
}

struct Held {
    counts: Rc<Counts>,
    busy: Cell<bool>,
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
            held: Rc::new(Held {
                counts: Rc::clone(counts),
                busy: Cell::new(false),
            }),
        }
    }

    /// Marks the connection busy: `dispatch` is called for its request.
    fn set_busy(&self) {
        if !self.held.busy.replace(true) {
            let counts = &self.held.counts;
            counts.busy.set(counts.busy.get().saturating_add(1));
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let counts = &self.counts;
        let open = counts.open.get().saturating_sub(1);
        counts.open.set(open);
        if self.busy.get() {
            counts.busy.set(counts.busy.get().saturating_sub(1));
        }
        if open <= counts.max / 2 {
            counts.warn.set(true);
        }
        counts.freed.notify_one();
    }
}

/// Takes a call of `dispatch` out of the list when its task ends, however it ends.
struct Listed {
    shared: Rc<Shared>,
    id: u64,
}

impl Drop for Listed {
    fn drop(&mut self) {
        self.shared.commands.borrow_mut().remove(&self.id);
    }
}

impl Shared {
    /// Calls `dispatch` in a task of its own, so that it runs to its end whatever becomes of
    /// the connection (N3). The answer comes through the returned channel; a channel that
    /// closes without an answer is a call that ended with a panic.
    pub(super) fn start_command<D: Dispatch + 'static>(
        self: &Rc<Shared>,
        dispatch: Rc<D>,
        command: &'static pero_contracts::api::CommandInfo,
        caller: Caller,
        body: Vec<u8>,
        slot: &Slot,
    ) -> tokio::sync::oneshot::Receiver<(u16, Vec<u8>)> {
        slot.set_busy();
        let slot = slot.clone();
        let (sender, receiver) = tokio::sync::oneshot::channel();
        let id = self.next_command.get();
        self.next_command.set(id.wrapping_add(1));
        let listed = Listed {
            shared: Rc::clone(self),
            id,
        };
        let task = tokio::task::spawn_local(async move {
            // Dropped when the call ends, in this order: the answer is handed on, the call
            // leaves the list, the connection lets go of its place.
            let _slot = slot;
            let _listed = listed;
            let answer = dispatch.dispatch(command, &caller, &body).await;
            // A connection that has ended drops the answer.
            let _ = sender.send(answer);
        });
        // The task has not run yet: nothing here waits.
        self.commands.borrow_mut().insert(
            id,
            Running {
                name: command.name,
                task,
            },
        );
        receiver
    }
}

/// Serves the socket until `shutdown` completes and the commands in flight have ended (Z1 to
/// Z6).
///
/// Called on a `tokio::runtime::LocalRuntime`, or inside a `LocalSet`, with the I/O driver
/// on. It uses no timer of Tokio itself: every wait is a sleep of `clock`. When it returns,
/// the socket is closed, the socket file is removed if the path still names it, and the
/// server holds no task, no sleep and no connection.
pub async fn serve<D: Dispatch + 'static>(
    listener: Listener,
    dispatch: Rc<D>,
    clock: SharedClock,
    limits: Limits,
    shutdown: impl Future<Output = ()>,
) {
    let (source, door) = listener.into_parts();
    serve_from(source, door, dispatch, clock, limits, shutdown).await;
}

/// Completes when the sleep does. Without a sleep it never completes.
async fn due(sleep: &mut Option<Sleep>) {
    poll_fn(|context| match sleep.as_mut() {
        Some(sleep) => sleep.as_mut().poll(context),
        None => Poll::Pending,
    })
    .await;
}

/// `serve` over any source of connections.
pub(crate) async fn serve_from<S: Source, D: Dispatch + 'static>(
    source: S,
    door: Door,
    dispatch: Rc<D>,
    clock: SharedClock,
    limits: Limits,
    shutdown: impl Future<Output = ()>,
) {
    let counts = Rc::new(Counts {
        max: limits.max_connections.max(1),
        open: Cell::new(0),
        busy: Cell::new(0),
        warn: Cell::new(true),
        freed: Notify::new(),
    });
    let shared = Rc::new(Shared {
        clock: clock.clone(),
        limits,
        stopping: Cell::new(false),
        commands: RefCell::new(BTreeMap::new()),
        next_command: Cell::new(0),
    });
    // A future of Tokio can report that it waits when the task has used up its budget for
    // one pass. `shutdown` is looked at without that budget, so a stop that has been asked
    // for is always found before the next connection is accepted (Z2).
    let mut shutdown = pin!(tokio::task::unconstrained(shutdown));
    // The tasks of the connections. They end when `serve` returns.
    let mut connections = JoinSet::new();
    let mut stopping = false;
    // The sleep of a stop that waits for busy connections (Z3).
    let mut drain: Option<Sleep> = None;
    // The sleep after an error of `accept` (X2).
    let mut pause: Option<Sleep> = None;
    // Whether the last answer of `accept` was an error (X1).
    let mut failing = false;

    loop {
        if stopping && counts.busy.get() == 0 {
            break;
        }
        let room = counts.open.get() < counts.max;
        // In this order at every pass: `shutdown` is looked at before a connection is
        // accepted and before every wait (Z1).
        tokio::select! {
            biased;
            () = &mut shutdown, if !stopping => {
                stopping = true;
                shared.stopping.set(true);
                let found = clock.now();
                if counts.busy.get() > 0 {
                    drain = Some(clock.sleep_until(found.saturating_add(limits.drain_timeout)));
                }
            }
            () = due(&mut drain), if drain.is_some() => break,
            // A connection is no longer open: there may be room again, a stop may have
            // nothing to wait for, and a pause after an error of `accept` is over.
            () = counts.freed.notified() => pause = None,
            () = due(&mut pause), if pause.is_some() => pause = None,
            accepted = source.accept(), if room && pause.is_none() => match accepted {
                Ok(stream) => {
                    failing = false;
                    // The credentials are read once, before a byte of the connection is.
                    let peer = source.peer_uid(&stream);
                    if let Ok(uid) = peer
                        && !admits(door.access, door.owner, uid)
                    {
                        log::warn!(
                            "closed a connection of the user id {uid}: the socket {} admits only the user of the daemon",
                            door.socket.display()
                        );
                        continue;
                    }
                    let caller = peer.ok().map(|uid| Caller::Local { uid });
                    let accepted = clock.now();
                    let slot = Slot::open(&counts);
                    connections.spawn_local(connection(
                        stream,
                        caller,
                        accepted,
                        Rc::clone(&shared),
                        Rc::clone(&dispatch),
                        slot,
                    ));
                }
                Err(error) => {
                    if !failing {
                        log::warn!(
                            "cannot accept a connection on the socket {}: {error}",
                            door.socket.display()
                        );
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
    drop(drain);
    drop(pause);

    // Every connection that is left is closed without an answer (Z4).
    connections.shutdown().await;
    // Every call of `dispatch` that has not returned is dropped where it waits. The list is
    // taken first: a task that ends takes itself out of the list.
    let running = std::mem::take(&mut *shared.commands.borrow_mut());
    for (_, command) in running {
        log::warn!("stopping with the command {} still running", command.name);
        command.task.abort();
        // Waited for, so that the call is dropped before `serve` returns. It ends as
        // cancelled, which is no fault.
        let _ = command.task.await;
    }

    door.remove_socket_file();
    // The socket is closed here.
    drop(source);
}
