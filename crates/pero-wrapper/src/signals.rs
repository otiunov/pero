//! The two doors to the signals of the system: the one that sends, and the one that listens.
//!
//! Every path of the crate that sends a signal receives a [`Sender`] as a value, and the code
//! that installs the listeners of the wrapper receives an [`Install`] as a value. The system
//! is named in exactly two functions of the crate, both in this file: [`Sender::system`] and
//! [`system_listener`]. Tests hand in a recorder and a scripted installation in their place.

use std::fmt;
use std::sync::Arc;
use std::task::{Context, Poll};

use pero_platform::{Signal, SignalError, SignalOutcome, SignalTarget};

/// What a sender is made of: it takes a target and a signal and says what became of it.
type SendFn = dyn Fn(SignalTarget, Signal) -> Result<SignalOutcome, SignalError> + Send + Sync;

/// The one way a signal leaves the crate.
#[derive(Clone)]
pub(crate) struct Sender(Arc<SendFn>);

impl Sender {
    /// The sender of the system. This is the one function of the crate that names it.
    pub(crate) fn system() -> Sender {
        Sender(Arc::new(pero_platform::send_signal))
    }

    /// A sender that tests put in the place of the system: a recorder.
    #[cfg(test)]
    pub(crate) fn recording(
        record: impl Fn(SignalTarget, Signal) -> Result<SignalOutcome, SignalError>
        + Send
        + Sync
        + 'static,
    ) -> Sender {
        Sender(Arc::new(record))
    }

    /// Hands the signal to the sender.
    pub(crate) fn send(
        &self,
        target: SignalTarget,
        signal: Signal,
    ) -> Result<SignalOutcome, SignalError> {
        (self.0)(target, signal)
    }
}

impl fmt::Debug for Sender {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Sender")
    }
}

/// The two signals the wrapper listens for, and no other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ListenFor {
    /// SIGTERM: a stop request.
    Terminate,
    /// SIGCHLD: a child has ended.
    Child,
}

impl ListenFor {
    /// The name of the signal, for the text of a failed installation.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            ListenFor::Terminate => "SIGTERM",
            ListenFor::Child => "SIGCHLD",
        }
    }
}

/// A listener for one signal. A notification that arrived since the last one was taken is
/// kept until it is taken; several of them count as one.
pub(crate) trait Listener {
    /// Takes the notification, or registers the waker for the next one.
    fn poll_recv(&mut self, context: &mut Context<'_>) -> Poll<()>;
}

/// The installation of a listener, as the code that carries it out receives it.
pub(crate) type Install<'a> = dyn Fn(ListenFor) -> std::io::Result<Box<dyn Listener>> + 'a;

/// Waits for the next notification of the listener.
pub(crate) async fn notified(listener: &mut dyn Listener) {
    std::future::poll_fn(|context| listener.poll_recv(context)).await;
}

/// Looks, without waiting, whether a notification has arrived, and takes it.
pub(crate) async fn has_arrived(listener: &mut dyn Listener) -> bool {
    std::future::poll_fn(|context| Poll::Ready(listener.poll_recv(context).is_ready())).await
}

/// A listener of the system.
struct SystemListener(tokio::signal::unix::Signal);

impl Listener for SystemListener {
    fn poll_recv(&mut self, context: &mut Context<'_>) -> Poll<()> {
        match self.0.poll_recv(context) {
            Poll::Ready(Some(())) => Poll::Ready(()),
            // A stream that has ended gives no notification any more.
            Poll::Ready(None) | Poll::Pending => Poll::Pending,
        }
    }
}

/// Installs a listener of the system. This is the one function of the crate that names the
/// installation of the system. It must be called on a Tokio runtime with the I/O driver.
pub(crate) fn system_listener(listen_for: ListenFor) -> std::io::Result<Box<dyn Listener>> {
    let kind = match listen_for {
        ListenFor::Terminate => tokio::signal::unix::SignalKind::terminate(),
        ListenFor::Child => tokio::signal::unix::SignalKind::child(),
    };
    let signal = tokio::signal::unix::signal(kind)?;
    Ok(Box::new(SystemListener(signal)))
}
