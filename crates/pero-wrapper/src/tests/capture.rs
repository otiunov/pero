//! The capture: cases 83 to 92, 95, 135 and 136 of 121-wrapper-logs, the case that
//! design review 2 asked for beside case 89 (its finding F14), and cases 34 and 35 of
//! 122-wrapper-grace-group: the capture next to the wait for the group.
//!
//! No process is started and nothing is sent: the capture reads pipes in memory and
//! scripted sources, takes its time from a `ManualClock`, and where the stop sequence runs
//! next to it, the shell is the scripted shell of the tests of 120 and the sender is the
//! recorder, over the fixed id P.
//!
//! No test here can hang. A pipe in memory waits while it is empty, so the capture cannot
//! spin on it. A scripted source never waits and has a limit of reads; the read past the
//! limit panics with what the test was waiting for. And the test waits for whatever the
//! capture has to bring about with [`until`], which gives up after 100 000 turns.

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use pero_contracts::state::{Exit, StepResult, StopCause};
use pero_contracts::step_log::LogStream;
use pero_contracts::{Clock, ManualClock, Timestamp};
use tokio::io::{AsyncRead, AsyncWriteExt, DuplexStream, ReadBuf};
use tokio::task::JoinHandle;

use crate::capture::{Capture, Captured, Sink, run};
use crate::command::{Outcome, result, run_with, supervise};
use crate::signals::{ListenFor, Listener};
use crate::{LOG_DRAIN, LogEncoder, LogFileError, Mask, WrapperError};

use super::encoder::{Line, lines_of};
use super::sequence::{EndsOn, Group, Parts, Script, State, exited};
use super::support::{
    Folders, KILL_GROUP, Notify, Recorder, TERMINATE_GROUP, after, document, key, manual_clock,
    names, secs, settle, t0, text,
};

/// Waits, for a bounded number of turns of the runtime, until `done` holds.
async fn until(what: &str, mut done: impl FnMut() -> bool) {
    for _ in 0..100_000 {
        if done() {
            return;
        }
        tokio::task::yield_now().await;
    }
    panic!("gave up waiting for {what}");
}

/// A sink that keeps every append, and fails at the append the test names.
#[derive(Clone, Default)]
struct Kept {
    appends: Rc<RefCell<Vec<Vec<u8>>>>,
    calls: Rc<Cell<usize>>,
    fails_at: Option<usize>,
    /// What `watched` held at the first append.
    watched: Rc<Cell<bool>>,
    watched_at_first_append: Rc<Cell<Option<bool>>>,
    /// What the capture that `start` ran reported about the log, once it has ended.
    given_up: Rc<Cell<Option<bool>>>,
    /// The append that fails does so as a drop of the middle that failed.
    fails_with_replace: bool,
}

impl Sink for Kept {
    fn append(&mut self, entries: &[u8]) -> Result<(), LogFileError> {
        self.calls.set(self.calls.get() + 1);
        if self.watched_at_first_append.get().is_none() {
            self.watched_at_first_append.set(Some(self.watched.get()));
        }
        if self.fails_at == Some(self.calls.get()) {
            let path = "/scripted/attempt-1.log".into();
            let source = std::io::Error::other("scripted");
            return Err(if self.fails_with_replace {
                LogFileError::Replace { path, source }
            } else {
                LogFileError::Append { path, source }
            });
        }
        self.appends.borrow_mut().push(entries.to_vec());
        Ok(())
    }
}

impl Kept {
    /// The lines of every append, in order.
    fn lines(&self) -> Vec<Line> {
        self.appends
            .borrow()
            .iter()
            .flat_map(|append| lines_of(append))
            .collect()
    }

    /// The texts of one stream, in order.
    fn texts(&self, stream: LogStream) -> Vec<String> {
        self.lines()
            .into_iter()
            .filter(|line| line.1 == stream)
            .map(|line| line.3)
            .collect()
    }

    fn appends(&self) -> usize {
        self.appends.borrow().len()
    }
}

/// The wait for the shell, as a test reports it: collected at a moment, or not at all.
#[derive(Clone, Default)]
struct Collected(Rc<RefCell<Report>>);

#[derive(Default)]
struct Report {
    /// What was reported: `Some(None)` is a wait that failed.
    at: Option<Option<Timestamp>>,
    waker: Option<Waker>,
}

impl Collected {
    fn report(&self, at: Option<Timestamp>) {
        let waker = {
            let mut state = self.0.borrow_mut();
            state.at = Some(at);
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    fn wait(&self) -> impl Future<Output = Option<Timestamp>> + use<> {
        let shared = Rc::clone(&self.0);
        std::future::poll_fn(move |context| {
            let mut state = shared.borrow_mut();
            match state.at {
                Some(at) => Poll::Ready(at),
                None => {
                    state.waker = Some(context.waker().clone());
                    Poll::Pending
                }
            }
        })
    }
}

/// What a scripted source returns at one read.
enum Next {
    Bytes(Vec<u8>),
    End,
    Error,
}

/// A source that never waits: every read returns at once what its script says. It counts
/// its reads, and the read past its limit panics.
struct Scripted {
    reads: Rc<Cell<usize>>,
    ends: Rc<Cell<usize>>,
    limit: usize,
    waiting_for: &'static str,
    script: Box<dyn FnMut(usize) -> Next>,
    /// What is left of a piece that was larger than the buffer of a read.
    rest: Vec<u8>,
}

impl Scripted {
    fn new(
        limit: usize,
        waiting_for: &'static str,
        script: impl FnMut(usize) -> Next + 'static,
    ) -> Scripted {
        Scripted {
            reads: Rc::default(),
            ends: Rc::default(),
            limit,
            waiting_for,
            script: Box::new(script),
            rest: Vec::new(),
        }
    }
}

impl AsyncRead for Scripted {
    fn poll_read(
        mut self: Pin<&mut Self>,
        _context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let read = self.reads.get() + 1;
        assert!(
            read <= self.limit,
            "the source was read {read} times while the test waited for: {}",
            self.waiting_for
        );
        self.reads.set(read);
        if self.rest.is_empty() {
            match (self.script)(read) {
                Next::Bytes(bytes) => self.rest = bytes,
                Next::End => {
                    self.ends.set(self.ends.get() + 1);
                    return Poll::Ready(Ok(()));
                }
                Next::Error => return Poll::Ready(Err(std::io::Error::other("scripted"))),
            }
        }
        let take = buffer.remaining().min(self.rest.len());
        buffer.put_slice(&self.rest[..take]);
        self.rest.drain(..take);
        Poll::Ready(Ok(()))
    }
}

/// Runs the capture as a task of this thread, with the wait for the shell that the test
/// reports through `collected`.
fn start<O, E>(
    out: O,
    err: E,
    mask: &Mask,
    sink: &Kept,
    clock: &ManualClock,
    collected: &Collected,
) -> JoinHandle<Option<Timestamp>>
where
    O: AsyncRead + Unpin + 'static,
    E: AsyncRead + Unpin + 'static,
{
    let encoder = LogEncoder::new(mask);
    let sink = sink.clone();
    let given_up = Rc::clone(&sink.given_up);
    let clock = clock.clone();
    let shell = collected.wait();
    tokio::task::spawn_local(async move {
        let step = key();
        let capture = Capture {
            out: Some(out),
            err: Some(err),
            encoder,
            sink,
            clock: &clock,
            step: &step,
        };
        let Captured {
            shell,
            log_given_up,
        } = run(capture, shell, |at: &Option<Timestamp>| *at).await;
        given_up.set(Some(log_given_up));
        shell
    })
}

/// Two pipes in memory, a clock at T0 and a sink: the scene of cases 83 to 86.
struct Pipes {
    clock: ManualClock,
    sink: Kept,
    collected: Collected,
    out: DuplexStream,
    err: DuplexStream,
    task: JoinHandle<Option<Timestamp>>,
}

fn pipes(mask: &Mask) -> Pipes {
    let clock = manual_clock();
    let sink = Kept::default();
    let collected = Collected::default();
    let (out, read_out) = tokio::io::duplex(4_096);
    let (err, read_err) = tokio::io::duplex(4_096);
    let task = start(read_out, read_err, mask, &sink, &clock, &collected);
    Pipes {
        clock,
        sink,
        collected,
        out,
        err,
        task,
    }
}

impl Pipes {
    /// The shell is reported as collected at T0 + 1 s, and the capture comes to its sleep.
    async fn collected_with_both_pipes_open(&self) {
        self.clock.set(after(1));
        self.collected.report(Some(after(1)));
        until("the sleep for the bound", || {
            self.clock.pending_sleeps() == 1
        })
        .await;
        assert_eq!(self.clock.next_deadline(), Some(after(2)));
    }
}

/// Case 83 (O4, O5, O6, H1, Y2).
#[tokio::test(flavor = "local")]
async fn every_read_is_written_at_once_with_the_time_of_the_clock() {
    let mut scene = pipes(&Mask::default());
    scene.out.write_all(b"a\n").await.unwrap();
    until("the entry a", || scene.sink.appends() == 1).await;
    scene.clock.set(after(3));
    scene.err.write_all(b"b\n").await.unwrap();
    until("the entry b", || scene.sink.appends() == 2).await;
    drop(scene.out);
    drop(scene.err);
    scene.collected.report(Some(after(3)));
    until("the end of the capture", || scene.task.is_finished()).await;
    assert_eq!(scene.task.await.unwrap(), Some(after(3)));

    assert_eq!(scene.sink.calls.get(), 2);
    assert_eq!(
        scene.sink.lines(),
        [
            (t0(), LogStream::Out, false, "a".to_owned()),
            (after(3), LogStream::Err, false, "b".to_owned()),
        ]
    );
    assert_eq!(scene.clock.pending_sleeps(), 0);
}

/// Case 84 (H3, H7).
#[tokio::test(flavor = "local")]
async fn after_the_collection_the_capture_reads_until_the_bound_on_the_clock() {
    let mut scene = pipes(&Mask::default());
    assert_eq!(LOG_DRAIN, secs(1));
    scene.collected_with_both_pipes_open().await;

    scene.out.write_all(b"late\n").await.unwrap();
    until("the entry late", || scene.sink.appends() == 1).await;
    assert_eq!(
        scene.sink.lines(),
        [(after(1), LogStream::Out, false, "late".to_owned())]
    );
    assert!(!scene.task.is_finished());

    scene.clock.advance(secs(1));
    until("the end of the capture at the bound", || {
        scene.task.is_finished()
    })
    .await;
    // Both pipes are still open on the other side.
    scene.out.write_all(b"x").await.unwrap_err();
    assert_eq!(scene.sink.appends(), 1);
    assert_eq!(scene.clock.pending_sleeps(), 0);
    // CS2 of 123-wrapper-log-cap: a stream that was cut off is no log that was given up.
    assert_eq!(scene.sink.given_up.get(), Some(false));
}

/// Case 85 (H3, M6, V12, I5).
#[tokio::test(flavor = "local")]
async fn at_the_bound_a_line_without_its_end_is_written_up_to_what_the_mask_holds() {
    let mut scene = pipes(&Mask::new(["tok-121-not-real"]));
    scene.collected_with_both_pipes_open().await;

    scene.out.write_all(b"seen\nx tok-121-not").await.unwrap();
    scene.err.write_all(b"also\nno end\xE2\x82").await.unwrap();
    until("the entries seen and also", || scene.sink.appends() == 2).await;
    assert_eq!(scene.sink.texts(LogStream::Out), ["seen"]);
    assert_eq!(scene.sink.texts(LogStream::Err), ["also"]);

    scene.clock.advance(secs(1));
    until("the end of the capture at the bound", || {
        scene.task.is_finished()
    })
    .await;
    let lines = scene.sink.lines();
    assert_eq!(
        lines[2..],
        [
            (after(2), LogStream::Out, false, "x ".to_owned()),
            (after(2), LogStream::Err, false, "no end".to_owned()),
        ]
    );
    for append in scene.sink.appends.borrow().iter() {
        let text = String::from_utf8(append.clone()).unwrap();
        assert!(!text.contains("tok-121"), "{text}");
        assert!(!text.contains('\u{FFFD}'), "{text}");
    }
    // CS2 of 123-wrapper-log-cap: a stream that was cut off is no log that was given up.
    assert_eq!(scene.sink.given_up.get(), Some(false));
}

/// Case 86 (H1).
#[tokio::test(flavor = "local")]
async fn pipes_that_end_after_the_collection_end_the_capture_without_the_clock() {
    let mut scene = pipes(&Mask::default());
    scene.collected_with_both_pipes_open().await;
    scene.out.write_all(b"tail").await.unwrap();
    drop(scene.out);
    drop(scene.err);
    until("the end of the capture with its pipes", || {
        scene.task.is_finished()
    })
    .await;
    assert_eq!(scene.clock.now(), after(1));
    assert_eq!(scene.clock.pending_sleeps(), 0);
    assert_eq!(
        scene.sink.lines(),
        [(after(1), LogStream::Out, false, "tail".to_owned())]
    );
}

/// Case 87 (J3, J4, J5).
#[tokio::test(flavor = "local")]
async fn after_a_failed_append_both_pipes_are_read_to_their_end_and_nothing_is_appended() {
    let source = |name: &'static str| {
        Scripted::new(
            10_000,
            "the end of both sources after the append that failed",
            move |read| match read {
                1..=3 => Next::Bytes(format!("{name}-{read}\n").into_bytes()),
                4..=7 => Next::Bytes(b"0123456789\n".repeat(50_000 / 11)),
                _ => Next::End,
            },
        )
    };
    let (out, err) = (source("o"), source("e"));
    let (out_reads, out_ends) = (Rc::clone(&out.reads), Rc::clone(&out.ends));
    let (err_reads, err_ends) = (Rc::clone(&err.reads), Rc::clone(&err.ends));
    let sink = Kept {
        fails_at: Some(2),
        ..Kept::default()
    };
    let clock = manual_clock();
    let collected = Collected::default();
    collected.report(Some(t0()));
    let task = start(out, err, &Mask::default(), &sink, &clock, &collected);
    until("the end of the capture", || task.is_finished()).await;
    assert_eq!(task.await.unwrap(), Some(t0()));

    assert_eq!(sink.calls.get(), 2);
    assert_eq!(sink.appends(), 1);
    assert_eq!((out_reads.get(), out_ends.get()), (8, 1));
    assert_eq!((err_reads.get(), err_ends.get()), (8, 1));
    // Case 44 of 123-wrapper-log-cap (CS1, CW2): the capture reports that the log was
    // given up.
    assert_eq!(sink.given_up.get(), Some(true));
}

/// Case 44 of 123-wrapper-log-cap, the other half (CS1, CW1): with a sink that never fails
/// the same two sources are read to their end, every read is appended, and the capture
/// reports that the log was not given up.
#[tokio::test(flavor = "local")]
async fn a_capture_whose_appends_all_succeed_reports_a_log_that_was_not_given_up() {
    let source = |name: &'static str| {
        Scripted::new(10_000, "the end of both sources", move |read| match read {
            1..=3 => Next::Bytes(format!("{name}-{read}\n").into_bytes()),
            4..=7 => Next::Bytes(b"0123456789\n".repeat(50_000 / 11)),
            _ => Next::End,
        })
    };
    let (out, err) = (source("o"), source("e"));
    let (out_reads, out_ends) = (Rc::clone(&out.reads), Rc::clone(&out.ends));
    let (err_reads, err_ends) = (Rc::clone(&err.reads), Rc::clone(&err.ends));
    let sink = Kept::default();
    let clock = manual_clock();
    let collected = Collected::default();
    collected.report(Some(t0()));
    let task = start(out, err, &Mask::default(), &sink, &clock, &collected);
    until("the end of the capture", || task.is_finished()).await;
    assert_eq!(task.await.unwrap(), Some(t0()));

    assert_eq!(sink.calls.get(), 14);
    assert_eq!(sink.appends(), 14);
    assert_eq!((out_reads.get(), out_ends.get()), (8, 1));
    assert_eq!((err_reads.get(), err_ends.get()), (8, 1));
    assert_eq!(sink.given_up.get(), Some(false));
}

/// Case 48 of 123-wrapper-log-cap (CW2, CY8): a drop of the middle that failed gives the
/// log up with one line at the level `warn`, which names the path and the step key and
/// holds neither a byte of the output nor a value.
#[tokio::test(flavor = "local")]
async fn a_failed_drop_is_logged_once_with_the_path_and_the_step_and_no_output() {
    super::trace::start();
    let script = |read| match read {
        1 => Next::Bytes(b"first-line-not-real\n".to_vec()),
        2 => Next::Bytes(b"the value is tok-123-not-real here\n".to_vec()),
        3 => Next::Bytes(b"after-the-failure-not-real\n".to_vec()),
        _ => Next::End,
    };
    let out = Scripted::new(100, "the end of the capture", script);
    let err = Scripted::new(100, "the end of the capture", script);
    let sink = Kept {
        fails_at: Some(4),
        fails_with_replace: true,
        ..Kept::default()
    };
    let clock = manual_clock();
    let collected = Collected::default();
    collected.report(Some(t0()));
    let mask = Mask::new(["tok-123-not-real"]);
    let task = start(out, err, &mask, &sink, &clock, &collected);
    until("the end of the capture", || task.is_finished()).await;
    assert_eq!(task.await.unwrap(), Some(t0()));
    assert_eq!(sink.given_up.get(), Some(true));
    assert_eq!(sink.calls.get(), 4);

    let lines: Vec<String> = super::trace::take()
        .into_iter()
        .filter(|line| line.starts_with("log "))
        .collect();
    assert_eq!(
        lines,
        [format!(
            "log WARN: cannot drop the middle of the log file /scripted/attempt-1.log: \
             scripted; the log of the step {} is given up, and its command goes on",
            key()
        )]
    );
    let line = &lines[0];
    assert!(line.contains("/scripted/attempt-1.log"), "{line}");
    assert!(line.contains(&key().to_string()), "{line}");
    for output in ["not-real", "tok-123", "the value", "***"] {
        assert!(!line.contains(output), "{line}");
    }
}

/// CS1, CS2, CS6, CE5 of 123-wrapper-log-cap (code review 1, F2): the capture over a real
/// `LogFile` whose drop fails while it copies, because the file was cut short behind the
/// back of the value. The capture reports the log as given up, the step result built from
/// that report says `write_failed`, both sources are read to their end, and the file that
/// has the name of the log is the one the failure found, without a temporary file beside it.
#[tokio::test(flavor = "local")]
async fn a_drop_that_fails_in_its_copy_gives_the_log_up_and_the_result_says_so() {
    use pero_contracts::state::LogStopCause;

    let folders = Folders::new();
    let path = folders.out.join("attempt-1.log");
    let log = crate::LogFile::with_cap(&path, crate::MIN_LOG_CAP).unwrap();
    // A second handle on the file of the log, to cut it short.
    let cut = std::fs::OpenOptions::new().write(true).open(&path).unwrap();

    // Every read is one line that makes an entry of 1 000 bytes. After 65 reads the file
    // has 65 011 bytes; the entry of the 66th does not fit under the cap of 65 536, and
    // just before it the file is cut to 30 000 bytes, between its head and its tail.
    let out = Scripted::new(100, "the end of the capture", move |read| {
        if read == 66 {
            cut.set_len(30_000).unwrap();
        }
        match read {
            1..=70 => {
                let mut line = vec![b'x'; 970];
                line.push(b'\n');
                Next::Bytes(line)
            }
            _ => Next::End,
        }
    });
    let out_state = (Rc::clone(&out.reads), Rc::clone(&out.ends));
    let err = ended();
    let clock = manual_clock();
    let step = folders.step("exit 0").log_file(text(&path));
    let outcome = Outcome {
        started_at: t0(),
        ended_at: t0(),
        exit: Exit::Exited { code: 0 },
        stop: None,
    };
    let capture = Capture {
        out: Some(out),
        err: Some(err),
        encoder: LogEncoder::new(&Mask::default()),
        sink: log,
        clock: &clock,
        step: &step.document.step,
    };
    let shell = outcome.clone();
    let captured = run(capture, async move { shell }, |outcome: &Outcome| {
        Some(outcome.ended_at)
    })
    .await;

    assert!(captured.log_given_up);
    assert_eq!(captured.shell, outcome);
    let written = result(&step.document, &captured.shell, captured.log_given_up);
    assert_eq!(written.log_stop, Some(LogStopCause::WriteFailed));
    assert_eq!(written.exit, Exit::Exited { code: 0 });
    assert_eq!(written.stop, None);
    assert_eq!((written.started_at, written.ended_at), (t0(), t0()));
    // The command was read to its end.
    assert_eq!((out_state.0.get(), out_state.1.get()), (71, 1));

    // The log is what the failure found: the header and 29 entries and the beginning of
    // one, 30 000 bytes, with no note; and nothing else is in its folder.
    let file = std::fs::read(&path).unwrap();
    assert_eq!(file.len(), 30_000);
    assert!(file.starts_with(b"pero-log 1\n2026-12-25T03:00:00.000Z out "));
    assert!(!file.windows(5).any(|window| window == b" gap "));
    assert_eq!(names(&folders.out), ["attempt-1.log"]);
}

/// Case 88 (O6, V12, J5).
#[tokio::test(flavor = "local")]
async fn a_read_that_fails_cuts_its_stream_off_and_the_other_is_read_to_its_end() {
    let out = Scripted::new(100, "the end of the capture", |read| match read {
        1 => Next::Bytes(b"a\nb tok-".to_vec()),
        _ => Next::Error,
    });
    let err = Scripted::new(100, "the end of the capture", |read| match read {
        1 => Next::Bytes(b"c\n".to_vec()),
        _ => Next::End,
    });
    let out_reads = Rc::clone(&out.reads);
    let (err_reads, err_ends) = (Rc::clone(&err.reads), Rc::clone(&err.ends));
    let sink = Kept::default();
    let clock = manual_clock();
    let collected = Collected::default();
    collected.report(Some(t0()));
    let mask = Mask::new(["tok-121-not-real"]);
    let task = start(out, err, &mask, &sink, &clock, &collected);
    until("the end of the capture", || task.is_finished()).await;
    assert_eq!(task.await.unwrap(), Some(t0()));

    assert_eq!(sink.texts(LogStream::Out), ["a", "b "]);
    assert_eq!(sink.texts(LogStream::Err), ["c"]);
    assert_eq!(out_reads.get(), 2);
    assert_eq!((err_reads.get(), err_ends.get()), (2, 1));
    // CS2 of 123-wrapper-log-cap: a stream that was cut off is no log that was given up.
    assert_eq!(sink.given_up.get(), Some(false));
}

/// The stop sequence of 120 over its scripted shell, next to a capture: what cases 89, 90
/// and 95 share.
struct Stopping {
    clock: ManualClock,
    sink: Kept,
    recorder: Recorder,
    terminate: Notify,
    asked_after_collection: Rc<Cell<bool>>,
    /// The state of the scripted shell: its looks.
    state: Rc<RefCell<State>>,
    task: JoinHandle<Result<StepResult, WrapperError>>,
}

fn stopping<O, E>(script: Script, clock: ManualClock, out: O, err: E) -> Stopping
where
    O: AsyncRead + Unpin + 'static,
    E: AsyncRead + Unpin + 'static,
{
    let sink = Kept::default();
    let parts = script.parts(&clock);
    let recorder = parts.recorder.clone();
    let terminate = parts.terminate.clone();
    let state = Rc::clone(&parts.state);
    let asked_after_collection = Rc::new(Cell::new(false));
    let task_sink = sink.clone();
    let task_clock = clock.clone();
    let task_asked = Rc::clone(&asked_after_collection);
    let task = tokio::task::spawn_local(async move {
        let mut parts: Parts = parts;
        let started_at = task_clock.now();
        let capture = Capture {
            out: Some(out),
            err: Some(err),
            encoder: LogEncoder::new(&Mask::default()),
            sink: task_sink,
            clock: &task_clock,
            step: &parts.step.document.step,
        };
        let captured = run(
            capture,
            supervise(
                &parts.step.document,
                started_at,
                &mut parts.shell,
                &task_clock,
                &mut parts.events,
            ),
            |supervised: &Result<Outcome, WrapperError>| {
                supervised.as_ref().ok().map(|outcome| outcome.ended_at)
            },
        )
        .await;
        task_asked.set(parts.asked_after_collection());
        // The step result, as `run_with` builds it from what the capture returned.
        captured
            .shell
            .map(|outcome| result(&parts.step.document, &outcome, captured.log_given_up))
    });
    Stopping {
        clock,
        sink,
        recorder,
        terminate,
        asked_after_collection,
        state,
        task,
    }
}

/// A source that is at its end from the start.
fn ended() -> Scripted {
    Scripted::new(10, "the end of a source that is at its end", |_| Next::End)
}

/// Case 89 (O7, Y2), with the list of signals that design review 2 corrected (F13): a
/// shell that ends at the termination signal gets the last kill, which is list 1 of GW10
/// of 122.
#[tokio::test(flavor = "local")]
async fn a_pipe_that_is_always_readable_does_not_keep_the_deadline_waiting() {
    let clock = manual_clock();
    let script = Script {
        ends_on: EndsOn::Terminate,
        ..Script::with_limits()
    };
    let recorder = script.recorder.clone();
    let source_clock = clock.clone();
    let out = Scripted::new(
        1_000,
        "the termination signal after the deadline passed at read 100",
        move |read| {
            if !recorder.records().is_empty() {
                return Next::End;
            }
            if read == 100 {
                source_clock.advance(secs(60));
            }
            Next::Bytes(b"x\n".to_vec())
        },
    );
    let reads = Rc::clone(&out.reads);
    let scene = stopping(script, clock, out, ended());
    until("the end of the step", || scene.task.is_finished()).await;
    let result = scene.task.await.unwrap().unwrap();

    assert_eq!(scene.recorder.records(), [TERMINATE_GROUP, KILL_GROUP]);
    // The sequence got its turn between read 100 and read 101.
    assert_eq!(reads.get(), 101);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, after(60));
    assert_eq!(scene.sink.texts(LogStream::Out), vec!["x"; 100]);
    assert!(!scene.asked_after_collection.get());
    assert_eq!(scene.clock.pending_sleeps(), 0);
}

/// Beside case 89 (O7, the half of the listeners; design review 2, F14): a stop request
/// that arrives inside a read of a pipe that is always readable is found before that pipe
/// is read again.
#[tokio::test(flavor = "local")]
async fn a_pipe_that_is_always_readable_does_not_keep_a_stop_request_waiting() {
    let clock = manual_clock();
    let script = Script {
        ends_on: EndsOn::Terminate,
        ..Script::new()
    };
    let recorder = script.recorder.clone();
    let fired: Rc<RefCell<Option<Notify>>> = Rc::default();
    let source_fired = Rc::clone(&fired);
    let out = Scripted::new(
        1_000,
        "the termination signal after the stop request at read 100",
        move |read| {
            if !recorder.records().is_empty() {
                return Next::End;
            }
            if read == 100 {
                source_fired
                    .borrow()
                    .as_ref()
                    .expect("the listener is known before the capture runs")
                    .fire();
            }
            Next::Bytes(b"x\n".to_vec())
        },
    );
    let reads = Rc::clone(&out.reads);
    let scene = stopping(script, clock, out, ended());
    *fired.borrow_mut() = Some(scene.terminate.clone());
    until("the end of the step", || scene.task.is_finished()).await;
    let result = scene.task.await.unwrap().unwrap();

    assert_eq!(scene.recorder.records(), [TERMINATE_GROUP, KILL_GROUP]);
    assert_eq!(reads.get(), 101);
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Requested));
    assert_eq!(result.ended_at, t0());
    assert!(!scene.asked_after_collection.get());
}

/// Case 90 (H4, H6).
#[tokio::test(flavor = "local")]
async fn a_stop_request_after_the_collection_changes_nothing() {
    let clock = manual_clock();
    clock.set(after(1));
    let script = Script {
        ended: Some(exited(0)),
        ..Script::new()
    };
    let (_out, read_out) = tokio::io::duplex(64);
    let (_err, read_err) = tokio::io::duplex(64);
    let scene = stopping(script, clock, read_out, read_err);
    until("the sleep for the bound", || {
        scene.clock.pending_sleeps() == 1
    })
    .await;
    assert_eq!(scene.clock.next_deadline(), Some(after(2)));

    scene.terminate.fire();
    settle().await;
    assert!(scene.recorder.records().is_empty());
    assert_eq!(scene.clock.pending_sleeps(), 1);
    assert_eq!(scene.clock.next_deadline(), Some(after(2)));
    assert!(!scene.task.is_finished());

    scene.clock.advance(secs(1));
    until("the end of the capture at the bound", || {
        scene.task.is_finished()
    })
    .await;
    let result = scene.task.await.unwrap().unwrap();
    assert_eq!(result.exit, Exit::Exited { code: 0 });
    assert_eq!(result.stop, None);
    assert_eq!(result.ended_at, after(1));
    assert!(scene.recorder.records().is_empty());
    assert!(!scene.asked_after_collection.get());
}

/// Case 95 (H8).
#[tokio::test(flavor = "local")]
async fn a_wait_that_fails_stops_the_reading_and_leaves_the_log_as_it_is() {
    let clock = manual_clock();
    let script = Script {
        collect_fails: true,
        ..Script::new()
    };
    let (mut out, read_out) = tokio::io::duplex(64);
    let (_err, read_err) = tokio::io::duplex(64);
    // A line, and a line without its end that an end or a cut would write.
    out.write_all(b"a\nb").await.unwrap();
    let scene = stopping(script, clock, read_out, read_err);
    until("the error of the wait", || scene.task.is_finished()).await;
    let error = scene.task.await.unwrap().unwrap_err();
    assert!(matches!(error, WrapperError::Wait { .. }));

    assert!(scene.sink.calls.get() <= 1);
    for line in scene.sink.lines() {
        assert_eq!(line.3, "a");
    }
    assert!(scene.recorder.records().is_empty());
    assert_eq!(scene.clock.pending_sleeps(), 0);
    // The pipes are closed.
    out.write_all(b"x").await.unwrap_err();
}

/// Case 135 (H3, H1, H7, D6).
#[tokio::test(flavor = "local")]
async fn a_pipe_that_is_always_readable_does_not_hold_the_capture_past_the_bound() {
    let clock = manual_clock();
    let source_clock = clock.clone();
    let out = Scripted::new(
        1_000,
        "the end of the capture at the bound of H3",
        move |read| {
            if read == 100 {
                source_clock.advance(LOG_DRAIN);
            }
            Next::Bytes(b"x\n".to_vec())
        },
    );
    let reads = Rc::clone(&out.reads);
    // The second pipe stays open and silent.
    let (_err, read_err) = tokio::io::duplex(64);
    let sink = Kept::default();
    let collected = Collected::default();
    collected.report(Some(t0()));
    let task = start(out, read_err, &Mask::default(), &sink, &clock, &collected);
    until("the end of the capture", || task.is_finished()).await;
    assert_eq!(task.await.unwrap(), Some(t0()));

    // No read follows the one that returned at the bound, and its bytes are not written.
    assert_eq!(reads.get(), 100);
    assert_eq!(
        sink.lines(),
        vec![(t0(), LogStream::Out, false, "x".to_owned()); 99]
    );
    assert_eq!(clock.pending_sleeps(), 0);
    // CS2 of 123-wrapper-log-cap: a stream that was cut off is no log that was given up.
    assert_eq!(sink.given_up.get(), Some(false));
}

/// Case 136 (O3, O4, O5, O8).
#[tokio::test(flavor = "local")]
async fn a_writer_that_fills_one_pipe_is_read_while_the_other_pipe_is_silent() {
    let clock = manual_clock();
    let (mut out, read_out) = tokio::io::duplex(1_024);
    let (mut err, read_err) = tokio::io::duplex(1_024);
    let sink = Kept::default();
    let collected = Collected::default();
    collected.report(Some(t0()));
    let task = start(
        read_out,
        read_err,
        &Mask::default(),
        &sink,
        &clock,
        &collected,
    );
    let written = Rc::clone(&sink.watched);
    let writer = tokio::task::spawn_local(async move {
        for number in 0..5_000 {
            err.write_all(format!("e-{number}\n").as_bytes())
                .await
                .unwrap();
        }
        drop(err);
        for number in 0..5_000 {
            out.write_all(format!("o-{number}\n").as_bytes())
                .await
                .unwrap();
        }
        drop(out);
        written.set(true);
    });
    until("the end of the writer and of the capture", || {
        writer.is_finished() && task.is_finished()
    })
    .await;
    writer.await.unwrap();
    task.await.unwrap();

    let expected = |letter: &str| -> Vec<String> {
        (0..5_000)
            .map(|number| format!("{letter}-{number}"))
            .collect()
    };
    assert_eq!(sink.texts(LogStream::Err), expected("e"));
    assert_eq!(sink.texts(LogStream::Out), expected("o"));
    for append in sink.appends.borrow().iter() {
        assert!(lines_of(append).len() <= 256);
    }
    assert_eq!(sink.watched_at_first_append.get(), Some(false));
}

fn working_listeners(_: ListenFor) -> std::io::Result<Box<dyn Listener>> {
    Ok(Box::new(Notify::default()))
}

/// Case 91 (G7, J2).
#[tokio::test(flavor = "local")]
async fn a_listener_that_cannot_be_installed_still_leaves_the_log() {
    for log_can_be_created in [true, false] {
        let folders = Folders::new();
        let log = if log_can_be_created {
            folders.out.join("attempt-1.log")
        } else {
            folders.out.join("missing").join("attempt-1.log")
        };
        let step = folders.step("echo ran > ran.txt").log_file(text(&log));
        let recorder = Recorder::new();
        let install = |_: ListenFor| -> std::io::Result<Box<dyn Listener>> {
            Err(std::io::Error::other("refused"))
        };
        let bytes = document(&step);
        let mut input = bytes.as_slice();
        run_with(&manual_clock(), &mut input, recorder.sender(), &install)
            .await
            .unwrap();

        let result = folders.result();
        assert_eq!(
            result.exit,
            Exit::NotStarted {
                error: "cannot listen for SIGTERM: refused".to_owned()
            }
        );
        assert_eq!((result.started_at, result.ended_at), (t0(), t0()));
        if log_can_be_created {
            assert_eq!(std::fs::read(&log).unwrap(), b"pero-log 1\n");
            assert_eq!(names(&folders.out), ["attempt-1.log", "result.json"]);
        } else {
            assert_eq!(names(&folders.out), ["result.json"]);
        }
        assert!(names(&folders.work).is_empty());
        assert!(recorder.records().is_empty());
    }
}

/// Case 92 (J1, J5).
#[tokio::test(flavor = "local")]
async fn a_log_that_cannot_be_created_stops_the_step_before_it_starts() {
    let folders = Folders::new();
    let log = folders.out.join("missing").join("attempt-1.log");
    let step = folders.step("echo ran > ran.txt").log_file(text(&log));
    let recorder = Recorder::new();
    let clock = manual_clock();
    clock.set(after(4));
    let bytes = document(&step);
    let mut input = bytes.as_slice();
    run_with(&clock, &mut input, recorder.sender(), &working_listeners)
        .await
        .unwrap();

    let result = folders.result();
    let Exit::NotStarted { error } = &result.exit else {
        panic!("expected NotStarted, found {:?}", result.exit);
    };
    let begins = format!("cannot create the log file {}: ", text(&log));
    assert!(error.starts_with(&begins), "{error}");
    assert!(error.len() > begins.len(), "{error}");
    assert!(!error.contains('\n'), "{error}");
    assert_eq!((result.started_at, result.ended_at), (after(4), after(4)));
    assert_eq!(result.stop, None);
    assert!(names(&folders.work).is_empty());
    assert_eq!(names(&folders.out), ["result.json"]);
    assert!(recorder.records().is_empty());
}

/// A source that waits until the test lets it go, is then readable at every read for a
/// number of reads of one line each, and then waits again.
struct Gated(Rc<RefCell<GatedState>>);

#[derive(Default)]
struct GatedState {
    /// How many reads return a line before the source waits again.
    left: usize,
    waker: Option<Waker>,
}

impl Gated {
    /// Lets the source go for `reads` reads.
    fn release(gate: &Rc<RefCell<GatedState>>, reads: usize) {
        let waker = {
            let mut state = gate.borrow_mut();
            state.left = reads;
            state.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl AsyncRead for Gated {
    fn poll_read(
        self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let mut state = self.0.borrow_mut();
        if state.left == 0 {
            state.waker = Some(context.waker().clone());
            return Poll::Pending;
        }
        state.left -= 1;
        buffer.put_slice(b"x\n");
        Poll::Ready(Ok(()))
    }
}

/// Case 34 of 122 (GC1, GC2; 121 O3, H3): what a member of the group writes while the
/// wrapper waits for it reaches the sink with the time of its read, and the bound of the
/// capture counts from the collection, which follows the wait for the group.
#[tokio::test(flavor = "local")]
async fn what_is_written_during_the_wait_for_the_group_is_captured() {
    let clock = manual_clock();
    let script = Script {
        ends_on: EndsOn::Terminate,
        group: Group::MemberBefore(after(61)),
        ..Script::with_limits()
    };
    // The writing end of the standard output stays open to the end of the test.
    let (mut out, read_out) = tokio::io::duplex(64);
    let scene = stopping(script, clock, read_out, ended());
    // The step starts at T0; then its deadline passes.
    until("the sleep for the deadline", || {
        scene.clock.next_deadline() == Some(after(60))
    })
    .await;
    scene.clock.set(after(60));
    until("the poll of the group", || {
        scene.clock.pending_sleeps() == 1 && scene.clock.next_deadline() == Some(after(61))
    })
    .await;
    settle().await;
    assert_eq!(scene.recorder.records(), [TERMINATE_GROUP]);

    out.write_all(b"alive\n").await.unwrap();
    until("the line of the member", || scene.sink.appends() == 1).await;
    assert_eq!(
        scene.sink.lines(),
        [(after(60), LogStream::Out, false, "alive".to_owned())]
    );
    settle().await;
    assert!(!scene.task.is_finished());
    assert_eq!(scene.clock.next_deadline(), Some(after(61)));

    scene.clock.set(after(61));
    until("the last kill", || scene.recorder.records().len() == 2).await;
    until("the sleep for the bound", || {
        scene.clock.pending_sleeps() == 1
    })
    .await;
    settle().await;
    assert_eq!(scene.recorder.records(), [TERMINATE_GROUP, KILL_GROUP]);
    assert!(!scene.task.is_finished());
    // `ended_at` and `LOG_DRAIN`.
    assert_eq!(scene.clock.pending_sleeps(), 1);
    assert_eq!(scene.clock.next_deadline(), Some(after(62)));

    scene.clock.set(after(62));
    until("the end of the capture at the bound", || {
        scene.task.is_finished()
    })
    .await;
    let result = scene.task.await.unwrap().unwrap();
    assert_eq!(result.exit, Exit::Signaled { signal: 15 });
    assert_eq!(result.stop, Some(StopCause::Timeout));
    assert_eq!(result.ended_at, after(61));
    assert!(!scene.asked_after_collection.get());
    scene.state.borrow().assert_discipline();
    drop(out);
}

/// Case 35 of 122 (GC3, GW5): a pipe that can be read, however often, causes no look at
/// the shell and none at its group.
#[tokio::test(flavor = "local")]
async fn reads_of_a_pipe_cause_no_look() {
    let clock = manual_clock();
    let script = Script {
        ends_on: EndsOn::Terminate,
        group: Group::Member,
        ..Script::with_limits()
    };
    let gate: Rc<RefCell<GatedState>> = Rc::default();
    let scene = stopping(script, clock, Gated(Rc::clone(&gate)), ended());
    // The step starts at T0; then its deadline passes.
    until("the sleep for the deadline", || {
        scene.clock.next_deadline() == Some(after(60))
    })
    .await;
    scene.clock.set(after(60));
    until("the poll of the group", || {
        scene.clock.pending_sleeps() == 1 && scene.clock.next_deadline() == Some(after(61))
    })
    .await;
    settle().await;
    let looks = {
        let state = scene.state.borrow();
        (state.looks(), state.group_looks())
    };
    assert!(looks.1 >= 1);

    Gated::release(&gate, 50);
    // Bounded by the turns of `until`, which fails at its bound.
    until("the 50 lines", || scene.sink.lines().len() == 50).await;
    settle().await;

    assert_eq!(
        scene.sink.lines(),
        vec![(after(60), LogStream::Out, false, "x".to_owned()); 50]
    );
    {
        let state = scene.state.borrow();
        assert_eq!((state.looks(), state.group_looks()), looks);
        state.assert_discipline();
    }
    assert_eq!(scene.recorder.records(), [TERMINATE_GROUP]);
    assert!(!scene.task.is_finished());
    assert_eq!(scene.clock.pending_sleeps(), 1);
    assert_eq!(scene.clock.next_deadline(), Some(after(61)));
}
