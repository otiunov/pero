//! A server of `pero_api::server` in the test process (task 150-api-server: its
//! specification, section 5.5 and the statements HS1 to HS6).
//!
//! A test that needs to hold a command open, to move a clock that it owns or to stop the
//! server cannot do so with the binary. [`Served`] serves a `Dispatch` of the test on a thread
//! of the test process, with a `ManualClock` that the test keeps a clone of.
//!
//! It starts no process and sends no signal, so the rules H11 and H15 of the harness are not
//! touched. Only [`Served::start`] and [`Served::stop`] wait, and both wait through
//! [`wait_for`]: a `bind` or a `serve` that hangs fails one test and not the test binary.

use std::error::Error;
use std::future::poll_fn;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender, TryRecvError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Poll, Waker};
use std::thread::JoinHandle;

use pero_api::server::{Dispatch, Limits, Listener, SocketAccess, serve};
use pero_contracts::{ManualClock, SharedClock};

use crate::wait::wait_for;

/// The `shutdown` of one `serve`: a flag that the test thread sets and that the server thread
/// waits for.
#[derive(Default)]
struct Stop {
    state: Mutex<StopState>,
}

#[derive(Default)]
struct StopState {
    begun: bool,
    /// The waker of the last poll of `begun`, while the flag is not set.
    waker: Option<Waker>,
}

impl Stop {
    fn lock(&self) -> MutexGuard<'_, StopState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Sets the flag and wakes the server thread. From here on `begun` is complete.
    fn begin(&self) {
        let waker = {
            let mut state = self.lock();
            state.begun = true;
            state.waker.take()
        };
        // Outside the lock: the waker belongs to the runtime of the server thread.
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    /// Completes once `begin` was called.
    async fn begun(&self) {
        poll_fn(|context| {
            let mut state = self.lock();
            if state.begun {
                Poll::Ready(())
            } else {
                state.waker = Some(context.waker().clone());
                Poll::Pending
            }
        })
        .await;
    }
}

/// A server of `pero_api::server` on a thread of the test process.
pub struct Served {
    socket: PathBuf,
    stop: Arc<Stop>,
    /// Set by the server thread after `serve` has returned and its runtime is gone.
    returned: Arc<AtomicBool>,
    /// The server thread; `None` only after `stop` has joined it.
    thread: Option<JoinHandle<()>>,
}

impl Served {
    /// Starts a thread with a Tokio `LocalRuntime` (current thread, I/O driver on), binds
    /// `socket` there with `access` and serves `make()` with `clock` and `limits`. Returns
    /// when the socket is bound. Panics with the chain of the `BindError` when it is not.
    ///
    /// `make` is called on the server thread, so the `Dispatch` need not be `Send`. The clones
    /// of a `ManualClock` share one time: the test keeps one and moves it.
    pub fn start<D, F>(
        socket: &Path,
        access: SocketAccess,
        clock: ManualClock,
        limits: Limits,
        make: F,
    ) -> Served
    where
        D: Dispatch + 'static,
        F: FnOnce() -> D + Send + 'static,
    {
        let stop = Arc::new(Stop::default());
        let returned = Arc::new(AtomicBool::new(false));
        let (report, bound) = mpsc::channel();

        let spawned = {
            let socket = socket.to_path_buf();
            let stop = Arc::clone(&stop);
            let returned = Arc::clone(&returned);
            std::thread::Builder::new()
                .name("served".to_owned())
                .spawn(move || {
                    run(socket, access, clock, limits, make, stop, &report);
                    // Reached only without a panic: `serve` has returned, or the socket was
                    // never bound, and the runtime with all its tasks is dropped.
                    returned.store(true, Ordering::SeqCst);
                })
        };
        let thread = match spawned {
            Ok(thread) => thread,
            Err(error) => panic!(
                "cannot start the server thread for the socket {}: {error}",
                socket.display()
            ),
        };

        // The one wait of `start` (HS1): the server thread reports once `Listener::bind` has
        // returned there. From then on a connection is accepted or waits in the queue.
        let what = format!("the server thread to bind the socket {}", socket.display());
        let outcome = wait_for(&what, || match bound.try_recv() {
            Ok(outcome) => Some(outcome),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(
                "the server thread ended before it had bound the socket".to_owned(),
            )),
        });
        if let Err(failure) = outcome {
            panic!("the server of a test did not start: {failure}");
        }

        Served {
            socket: socket.to_path_buf(),
            stop,
            returned,
            thread: Some(thread),
        }
    }

    /// The path of the socket.
    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// Completes the `shutdown` of `serve`. Does not wait. A second call does nothing.
    pub fn begin_stop(&self) {
        self.stop.begin();
    }

    /// Whether `serve` has returned and the thread has ended. Panics when the thread has ended
    /// with a panic: `serve` has not returned then, and no wait for it can end.
    pub fn stopped(&self) -> bool {
        let Some(thread) = self.thread.as_ref() else {
            return true;
        };
        if !thread.is_finished() {
            return false;
        }
        if !self.returned.load(Ordering::SeqCst) {
            panic!(
                "the server thread of the socket {} has ended with a panic: `serve` did not return",
                self.socket.display()
            );
        }
        true
    }

    /// `begin_stop`, then waits with `wait_for` until `stopped`, then joins the thread.
    pub fn stop(mut self) {
        self.begin_stop();
        let what = format!("the server on the socket {} to stop", self.socket.display());
        wait_for(&what, || self.stopped().then_some(()));
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            panic!(
                "the server thread of the socket {} has ended with a panic",
                self.socket.display()
            );
        }
    }
}

/// `begin_stop`, without waiting and without joining: the thread ends by itself. Never blocks
/// and never panics.
impl Drop for Served {
    fn drop(&mut self) {
        self.stop.begin();
    }
}

/// What the server thread does (HS2): it builds the runtime, binds the socket, reports the
/// outcome of the bind and runs `serve` to its end, and nothing else.
fn run<D, F>(
    socket: PathBuf,
    access: SocketAccess,
    clock: ManualClock,
    limits: Limits,
    make: F,
    stop: Arc<Stop>,
    report: &Sender<Result<(), String>>,
) where
    D: Dispatch + 'static,
    F: FnOnce() -> D,
{
    // A result of `send` is not looked at: the receiver is gone only when `start` has given
    // up, and then nobody reads the report.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build_local(Default::default());
    let runtime = match runtime {
        Ok(runtime) => runtime,
        Err(error) => {
            let _ = report.send(Err(format!(
                "cannot build the runtime of the server thread: {error}"
            )));
            return;
        }
    };
    runtime.block_on(async {
        let listener = match Listener::bind(socket, access).await {
            Ok(listener) => listener,
            Err(error) => {
                let _ = report.send(Err(chain(&error)));
                return;
            }
        };
        let _ = report.send(Ok(()));
        let clock: SharedClock = Arc::new(clock);
        // The future owns its part of the flag, so it borrows nothing of this thread.
        let shutdown = async move { stop.begun().await };
        serve(listener, Rc::new(make()), clock, limits, shutdown).await;
    });
}

/// An error with its causes, joined by `: `.
fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}
