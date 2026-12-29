//! What the test modules share: the fixed values, the folders, the recorder that stands in
//! the place of the system sender, and the scripted listener.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use pero_contracts::state::{StateFile, StepKey, StepResult};
use pero_contracts::{Duration, ManualClock, RunId, StepId, Timestamp};
use pero_platform::{Pid, Signal, SignalError, SignalOutcome, SignalTarget};

use crate::StepStart;
use crate::signals::{Listener, Sender};

/// The one id that a test hands to a path that could send: the largest process id, which
/// neither system gives to a process or to a process group.
pub(super) const P: u32 = 2_147_483_647;

pub(super) fn t0() -> Timestamp {
    "2026-12-25T03:00:00.000Z".parse().unwrap()
}

/// T0 and this many seconds.
pub(super) fn after(seconds: u64) -> Timestamp {
    t0().checked_add(secs(seconds)).unwrap()
}

pub(super) fn secs(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

pub(super) fn manual_clock() -> ManualClock {
    ManualClock::new(t0())
}

pub(super) fn run_id() -> RunId {
    RunId::new(t0(), 7)
}

pub(super) fn key() -> StepKey {
    StepKey::Step(StepId::new("hello").unwrap())
}

pub(super) fn text(path: &Path) -> String {
    path.to_str().unwrap().to_owned()
}

/// Lets the tasks of the thread run until each of them waits.
pub(super) async fn settle() {
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
}

/// A temporary folder with a working directory `work` and a folder `out` for the result file.
pub(super) struct Folders {
    _temp: tempfile::TempDir,
    pub(super) work: PathBuf,
    pub(super) out: PathBuf,
}

impl Folders {
    pub(super) fn new() -> Folders {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let work = root.join("work");
        let out = root.join("out");
        std::fs::create_dir(&work).unwrap();
        std::fs::create_dir(&out).unwrap();
        Folders {
            _temp: temp,
            work,
            out,
        }
    }

    pub(super) fn result_file(&self) -> PathBuf {
        self.out.join("result.json")
    }

    pub(super) fn step(&self, command: &str) -> StepStart {
        StepStart::new(
            run_id(),
            key(),
            1,
            command,
            text(&self.work),
            text(&self.result_file()),
        )
    }

    pub(super) fn result(&self) -> StepResult {
        StepResult::from_json(&std::fs::read(self.result_file()).unwrap()).unwrap()
    }
}

pub(super) fn document(step: &StepStart) -> Vec<u8> {
    serde_json::to_vec(&step.document).unwrap()
}

pub(super) fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// What the recorder answers to a signal.
#[derive(Debug, Clone, Copy)]
pub(super) enum Answer {
    Sent,
    NoSuchProcess,
    /// `SignalError::NotPermitted`.
    Error,
}

#[derive(Debug)]
struct Recorded {
    records: Vec<String>,
    /// The answers to the next signals; when they are used up, `always`.
    next: VecDeque<Answer>,
    always: Answer,
}

/// Stands in the place of the system sender: it keeps what it was asked to send and sends
/// nothing.
#[derive(Debug, Clone)]
pub(super) struct Recorder(Arc<Mutex<Recorded>>);

impl Recorder {
    pub(super) fn new() -> Recorder {
        Recorder::answering(Answer::Sent)
    }

    pub(super) fn answering(always: Answer) -> Recorder {
        Recorder(Arc::new(Mutex::new(Recorded {
            records: Vec::new(),
            next: VecDeque::new(),
            always,
        })))
    }

    /// The answers to the next signals, in order.
    pub(super) fn then(self, answers: &[Answer]) -> Recorder {
        self.0.lock().unwrap().next.extend(answers.iter().copied());
        self
    }

    pub(super) fn sender(&self) -> Sender {
        let recorded = Arc::clone(&self.0);
        Sender::recording(move |target, signal| {
            let mut recorded = recorded.lock().unwrap();
            recorded.records.push(record(signal, target));
            let always = recorded.always;
            match recorded.next.pop_front().unwrap_or(always) {
                Answer::Sent => Ok(SignalOutcome::Sent),
                Answer::NoSuchProcess => Ok(SignalOutcome::NoSuchProcess),
                Answer::Error => Err(SignalError::NotPermitted { target }),
            }
        })
    }

    /// What was recorded, each as `Terminate→process group 2147483647`.
    pub(super) fn records(&self) -> Vec<String> {
        self.0.lock().unwrap().records.clone()
    }
}

fn record(signal: Signal, target: SignalTarget) -> String {
    format!("{signal:?}→{target}")
}

/// The record of the termination signal for the process `pid`.
pub(super) fn terminate_process(pid: u32) -> String {
    record(
        Signal::Terminate,
        SignalTarget::Process(Pid::new(pid).unwrap()),
    )
}

/// The records of the stop sequence for the scripted id P.
pub(super) const TERMINATE_GROUP: &str = "Terminate→process group 2147483647";
pub(super) const KILL_GROUP: &str = "Kill→process group 2147483647";
pub(super) const KILL_PROCESS: &str = "Kill→process 2147483647";

#[derive(Debug, Default)]
struct Notified {
    arrived: bool,
    waker: Option<Waker>,
}

/// A scripted listener: the test fires it. Like a listener of the system it keeps one
/// notification until it is taken.
#[derive(Debug, Clone, Default)]
pub(super) struct Notify(Rc<RefCell<Notified>>);

impl Notify {
    pub(super) fn fire(&self) {
        let waker = {
            let mut notified = self.0.borrow_mut();
            notified.arrived = true;
            notified.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl Listener for Notify {
    fn poll_recv(&mut self, context: &mut Context<'_>) -> Poll<()> {
        let mut notified = self.0.borrow_mut();
        if notified.arrived {
            notified.arrived = false;
            Poll::Ready(())
        } else {
            notified.waker = Some(context.waker().clone());
            Poll::Pending
        }
    }
}
