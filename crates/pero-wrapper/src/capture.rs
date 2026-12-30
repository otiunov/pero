//! The capture: the two outputs of a command are read and written to the log of the
//! attempt, next to the wait for the shell and the stop sequence, in one future.
//!
//! The capture is written against values it is given: two sources of bytes, a sink for
//! encoded entries, the clock, and the future that waits for the shell and stops it, with
//! the moment at which the shell was collected. It starts nothing, holds no sender and
//! sends nothing: a process that still holds a pipe when the capture ends is left alone
//! and finds the pipe closed at its next write.
//!
//! The work is done in passes. One pass gives the wait for the shell its turn first, so
//! that an ended child, a stop request, a passed deadline and the end of the grace are
//! found and acted on, and then takes at most one read from each pipe. After a pass that
//! read something the runtime gets a turn, which is what shows a listener a signal of the
//! system, and the next pass begins. So between two reads of one pipe the stop sequence
//! always has its turn, also against a pipe that is readable at every moment, and no pipe
//! is read to its end before the other is looked at.
//!
//! How the reading of a stream stops:
//!
//! - A read that returns no bytes is the real end of the stream: `LogEncoder::end`.
//! - At the bound, [`LOG_DRAIN`] on the clock after the shell was collected, and after a
//!   read that failed, the stream is cut off: `LogEncoder::cut_off`. The pipe is closed
//!   while a process may still hold its other end; that process finds it closed at its
//!   next write.
//! - In two places the reading stops and neither is called, because nothing is written to
//!   the log any more: when the system cannot wait for the shell, and for every stream
//!   after an append to the log has failed. After a failed append both pipes are still read
//!   to their end or to the bound, and the bytes are dropped, so that the command neither
//!   blocks nor finds its output closed.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll};

use pero_contracts::state::StepKey;
use pero_contracts::step_log::LogStream;
use pero_contracts::{Clock, Duration, Sleep, Timestamp};
use tokio::io::{AsyncRead, ReadBuf};

use crate::encoder::LogEncoder;
use crate::logfile::{LogFile, LogFileError};

/// How long the wrapper goes on reading a pipe that is still open after the shell of the
/// step was collected.
pub const LOG_DRAIN: Duration = Duration::from_secs(1);

/// The most bytes that one read takes.
const READ_SIZE: usize = 65_536;

/// Where the encoded entries go. The log file is one such place; tests have others.
pub(crate) trait Sink {
    /// Appends whole encoded entries.
    fn append(&mut self, entries: &[u8]) -> Result<(), LogFileError>;
}

impl Sink for LogFile {
    fn append(&mut self, entries: &[u8]) -> Result<(), LogFileError> {
        LogFile::append(self, entries)
    }
}

/// What the capture is given, besides the wait for the shell.
pub(crate) struct Capture<'a, O, E, K> {
    /// The reading end of the standard output of the command; `None` when there is none.
    pub(crate) out: Option<O>,
    /// The reading end of the standard error of the command; `None` when there is none.
    pub(crate) err: Option<E>,
    /// Turns the bytes into entries.
    pub(crate) encoder: LogEncoder,
    /// Takes the entries.
    pub(crate) sink: K,
    /// The one source of time.
    pub(crate) clock: &'a dyn Clock,
    /// The command of the run, for the log lines of the wrapper.
    pub(crate) step: &'a StepKey,
}

/// What the capture returns.
pub(crate) struct Captured<T> {
    /// What the wait for the shell returned.
    pub(crate) shell: T,
    /// Whether the log was given up: an append to the sink returned an error.
    pub(crate) log_given_up: bool,
}

/// Runs the capture next to `shell`, the future that waits for the shell of the step and
/// stops it, and returns what that future returned, once the capture has ended too, and
/// whether the log was given up.
///
/// `collected_at` reads from that value the moment at which the shell was collected. From
/// that moment the capture goes on for at most [`LOG_DRAIN`] on the clock. `None` means
/// that the system could not wait for the shell: the capture then stops at once and leaves
/// the log as it is.
///
/// When this returns, both sources and the sink are dropped: the pipes and the log are
/// closed.
pub(crate) async fn run<O, E, K, F, T>(
    capture: Capture<'_, O, E, K>,
    shell: F,
    collected_at: impl Fn(&T) -> Option<Timestamp>,
) -> Captured<T>
where
    O: AsyncRead + Unpin,
    E: AsyncRead + Unpin,
    K: Sink,
    F: Future<Output = T>,
{
    let Capture {
        out,
        err,
        encoder,
        sink,
        clock,
        step,
    } = capture;
    let mut shell = pin!(shell);
    let mut outcome: Option<T> = None;
    let mut out = out;
    let mut err = err;
    let mut writer = Writer {
        encoder,
        sink: Some(sink),
        clock,
        step,
        buffer: vec![0; READ_SIZE],
        entries: Vec::new(),
        bound: None,
    };
    let mut bound_sleep: Option<Sleep> = None;

    loop {
        let pass = std::future::poll_fn(|context| {
            // The turn of the wait for the shell and of the stop sequence, before any read.
            if outcome.is_none()
                && let Poll::Ready(value) = shell.as_mut().poll(context)
            {
                match collected_at(&value) {
                    Some(ended_at) => {
                        let bound = ended_at.saturating_add(LOG_DRAIN);
                        writer.bound = Some(bound);
                        bound_sleep = Some(clock.sleep_until(bound));
                    }
                    None => {
                        // The system could not wait for the shell: the reading stops and
                        // the log stays as it is.
                        out = None;
                        err = None;
                    }
                }
                outcome = Some(value);
            }

            // At most one read from each pipe.
            let mut read_something = false;
            match writer.read(&mut out, LogStream::Out, context) {
                Read::Nothing => {}
                Read::Something => read_something = true,
                Read::AtTheBound => {
                    writer.cut_off(&mut out, LogStream::Out);
                    writer.cut_off(&mut err, LogStream::Err);
                }
            }
            match writer.read(&mut err, LogStream::Err, context) {
                Read::Nothing => {}
                Read::Something => read_something = true,
                Read::AtTheBound => {
                    writer.cut_off(&mut out, LogStream::Out);
                    writer.cut_off(&mut err, LogStream::Err);
                }
            }
            if out.is_none() && err.is_none() {
                return Poll::Ready(Pass::Ended);
            }
            if read_something {
                return Poll::Ready(Pass::ReadSomething);
            }

            // Nothing to read: the bound is waited for on the clock.
            if let Some(sleep) = bound_sleep.as_mut()
                && sleep.as_mut().poll(context).is_ready()
            {
                writer.cut_off(&mut out, LogStream::Out);
                writer.cut_off(&mut err, LogStream::Err);
                return Poll::Ready(Pass::Ended);
            }
            Poll::Pending
        })
        .await;
        match pass {
            Pass::Ended => break,
            // One turn of the runtime between two reads of a pipe. It waits for nothing:
            // no timer and no clock are involved.
            Pass::ReadSomething => tokio::task::yield_now().await,
        }
    }

    // The capture has ended: nothing more is read or appended, and the pipes, the log and
    // the sleep on the clock are closed and dropped.
    drop(bound_sleep);
    // The sink is gone exactly when an append has failed.
    let log_given_up = writer.sink.is_none();
    drop(writer);
    let shell = match outcome {
        Some(value) => value,
        // Both streams ended while the shell still runs.
        None => shell.await,
    };
    Captured {
        shell,
        log_given_up,
    }
}

/// What one pass did.
enum Pass {
    /// A read returned something: the next pass follows after a turn of the runtime.
    ReadSomething,
    /// The reading of both streams has stopped.
    Ended,
}

/// What one look at a pipe gave.
enum Read {
    /// Nothing to read now, or the stream is not read any more.
    Nothing,
    /// Bytes, the end of the stream, or an error.
    Something,
    /// Bytes at the bound or after it: they are not written, and no read follows.
    AtTheBound,
}

/// What turns reads into the log: the encoder, the sink, and the time of every read.
struct Writer<'a, K> {
    encoder: LogEncoder,
    /// `None` once an append has failed: the log of this attempt is given up.
    sink: Option<K>,
    clock: &'a dyn Clock,
    step: &'a StepKey,
    /// The bytes of one read.
    buffer: Vec<u8>,
    /// The entries of one read.
    entries: Vec<u8>,
    /// The moment at which the capture stops for good, once the shell is collected.
    bound: Option<Timestamp>,
}

impl<K: Sink> Writer<'_, K> {
    /// Takes one read from the pipe, when it has something, and writes what it completes.
    fn read<R: AsyncRead + Unpin>(
        &mut self,
        source: &mut Option<R>,
        stream: LogStream,
        context: &mut Context<'_>,
    ) -> Read {
        let Some(pipe) = source.as_mut() else {
            return Read::Nothing;
        };
        let mut buffer = ReadBuf::new(&mut self.buffer);
        let read = match Pin::new(pipe).poll_read(context, &mut buffer) {
            Poll::Pending => return Read::Nothing,
            Poll::Ready(read) => read,
        };
        let filled = buffer.filled().len();
        // The time of this read, for everything it completes.
        let at = self.clock.now();
        match read {
            Ok(()) if filled == 0 => {
                // The pipe is at its end: every process that held it has gone.
                if self.sink.is_some() {
                    self.encoder.end(at, stream, &mut self.entries);
                    self.append();
                }
                *source = None;
            }
            Ok(()) => {
                if self.bound.is_some_and(|bound| at >= bound) {
                    return Read::AtTheBound;
                }
                if self.sink.is_some() {
                    let Writer {
                        encoder,
                        buffer,
                        entries,
                        ..
                    } = self;
                    encoder.push(at, stream, buffer.get(..filled).unwrap_or(&[]), entries);
                    self.append();
                }
            }
            Err(error) => {
                log::warn!(
                    "cannot read the {} of the command of the step {}: {error}; the rest of it is not in the log",
                    name(stream),
                    self.step
                );
                if self.sink.is_some() {
                    self.encoder.cut_off(at, stream, &mut self.entries);
                    self.append();
                }
                *source = None;
            }
        }
        Read::Something
    }

    /// Stops reading a stream that has not ended: the line without its end is written up
    /// to what the mask holds back, and the pipe is closed.
    fn cut_off<R>(&mut self, source: &mut Option<R>, stream: LogStream) {
        if source.is_none() {
            return;
        }
        if self.sink.is_some() {
            let at = self.clock.now();
            self.encoder.cut_off(at, stream, &mut self.entries);
            self.append();
        }
        *source = None;
    }

    /// Appends the entries of one read with one call, when there are any. After a failure
    /// nothing is appended to the log of this attempt any more.
    fn append(&mut self) {
        if self.entries.is_empty() {
            return;
        }
        if let Some(sink) = self.sink.as_mut()
            && let Err(error) = sink.append(&self.entries)
        {
            let (LogFileError::Create { source, .. }
            | LogFileError::Append { source, .. }
            | LogFileError::Replace { source, .. }) = &error;
            log::warn!(
                "{error}: {source}; the log of the step {} is given up, and its command goes on",
                self.step
            );
            self.sink = None;
        }
        self.entries.clear();
    }
}

/// The name of a stream in a log line of the wrapper.
fn name(stream: LogStream) -> &'static str {
    match stream {
        LogStream::Out => "standard output",
        LogStream::Err => "standard error",
    }
}
