//! `SCRIPT`: a store of the test that answers each method from a list and records every
//! call with its arguments. It touches no file.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future;
use std::io;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use pero_contracts::api::RunRef;
use pero_contracts::state::RunStatus;
use pero_contracts::{Duration, RunId, SpaceName, Timestamp, WorkflowName};
use pero_platform::Platform;
use pero_state::{
    ForeignEntries, ListRunsError, LogsRemoval, OldRuns, OldRunsQuery, PruneError, PruneStore,
    RunRemoval, RunStanding, StorageError, Sweep, TreeSize,
};

use crate::prune::cleanup::cleanup;
use crate::{CleanupError, DaemonLogLimits, PruneContext, PruneReport, PruneSettings};

/// The seconds of a day.
pub(super) const DAY: u64 = 86_400;

/// One call of the store, with its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Call {
    Sweep(Timestamp),
    OldRuns { after: Option<RunRef>, limit: u32 },
    Standing(RunRef),
    RemoveRun(RunRef, Timestamp),
    RemoveLogs(RunRef),
    Size,
}

/// The scripted store.
#[derive(Default)]
pub(super) struct Script {
    sweeps: RefCell<VecDeque<Result<Sweep, PruneError>>>,
    pages: RefCell<VecDeque<Result<OldRuns, ListRunsError>>>,
    standings: RefCell<VecDeque<Result<RunStanding, StorageError>>>,
    removals: RefCell<VecDeque<Result<RunRemoval, PruneError>>>,
    logs: RefCell<VecDeque<Result<LogsRemoval, PruneError>>>,
    sizes: RefCell<VecDeque<Result<TreeSize, PruneError>>>,
    calls: Rc<RefCell<Vec<Call>>>,
}

impl Script {
    pub(super) fn new() -> Script {
        Script::default()
    }

    /// The next answer of `sweep_leftovers`. Without one the sweep finds nothing.
    pub(super) fn sweep(self, answer: Result<Sweep, PruneError>) -> Script {
        self.sweeps.borrow_mut().push_back(answer);
        self
    }

    /// The next answer of `old_runs`.
    pub(super) fn page(self, answer: Result<OldRuns, ListRunsError>) -> Script {
        self.pages.borrow_mut().push_back(answer);
        self
    }

    /// The next answer of `run_standing`.
    pub(super) fn standing(self, answer: Result<RunStanding, StorageError>) -> Script {
        self.standings.borrow_mut().push_back(answer);
        self
    }

    /// The next answer of `remove_run`.
    pub(super) fn removal(self, answer: Result<RunRemoval, PruneError>) -> Script {
        self.removals.borrow_mut().push_back(answer);
        self
    }

    /// The next answer of `remove_run_logs`.
    pub(super) fn logs(self, answer: Result<LogsRemoval, PruneError>) -> Script {
        self.logs.borrow_mut().push_back(answer);
        self
    }

    /// The next answer of `runs_size`.
    pub(super) fn size(self, answer: Result<TreeSize, PruneError>) -> Script {
        self.sizes.borrow_mut().push_back(answer);
        self
    }

    /// Every call so far, in its order.
    pub(super) fn calls(&self) -> Vec<Call> {
        self.calls.borrow().clone()
    }

    /// The list of the calls, for a writer that looks at it while the cleanup works.
    pub(super) fn shared_calls(&self) -> Rc<RefCell<Vec<Call>>> {
        Rc::clone(&self.calls)
    }

    /// Fails the test when an answer of the script was not asked for.
    pub(super) fn assert_used_up(&self) {
        assert!(self.sweeps.borrow().is_empty(), "a sweep was not asked for");
        assert!(self.pages.borrow().is_empty(), "a page was not asked for");
        assert!(
            self.standings.borrow().is_empty(),
            "a standing was not asked for"
        );
        assert!(
            self.removals.borrow().is_empty(),
            "a removal was not asked for"
        );
        assert!(
            self.logs.borrow().is_empty(),
            "a removal of logs was not asked for"
        );
        assert!(self.sizes.borrow().is_empty(), "a size was not asked for");
    }

    fn record(&self, call: Call) {
        self.calls.borrow_mut().push(call);
    }
}

/// The next answer of a list; a call that the script does not expect fails the test.
fn next<T>(answers: &RefCell<VecDeque<T>>, method: &str, calls: &Rc<RefCell<Vec<Call>>>) -> T {
    match answers.borrow_mut().pop_front() {
        Some(answer) => answer,
        None => panic!(
            "the script has no answer for this call of {method}; the calls were {:#?}",
            calls.borrow()
        ),
    }
}

impl PruneStore for Script {
    async fn old_runs(&self, query: &OldRunsQuery) -> Result<OldRuns, ListRunsError> {
        self.record(Call::OldRuns {
            after: query.after.clone(),
            limit: query.limit,
        });
        next(&self.pages, "old_runs", &self.calls)
    }

    async fn run_standing(&self, run: &RunRef) -> Result<RunStanding, StorageError> {
        self.record(Call::Standing(run.clone()));
        next(&self.standings, "run_standing", &self.calls)
    }

    async fn remove_run(&self, run: &RunRef, now: Timestamp) -> Result<RunRemoval, PruneError> {
        self.record(Call::RemoveRun(run.clone(), now));
        next(&self.removals, "remove_run", &self.calls)
    }

    async fn remove_run_logs(&self, run: &RunRef) -> Result<LogsRemoval, PruneError> {
        self.record(Call::RemoveLogs(run.clone()));
        next(&self.logs, "remove_run_logs", &self.calls)
    }

    async fn sweep_leftovers(&self, now: Timestamp) -> Result<Sweep, PruneError> {
        self.record(Call::Sweep(now));
        match self.sweeps.borrow_mut().pop_front() {
            Some(answer) => answer,
            None => Ok(Sweep {
                parked: 0,
                temporary: 0,
                freed: TreeSize::default(),
                failed: 0,
                first_failure: None,
            }),
        }
    }

    async fn runs_size(&self) -> Result<TreeSize, PruneError> {
        self.record(Call::Size);
        next(&self.sizes, "runs_size", &self.calls)
    }
}

/// One poll with `Waker::noop()`; the future must be ready.
pub(super) fn ready<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the future is not ready at its first poll"),
    }
}

/// The time of every scripted cleanup.
pub(super) fn now() -> Timestamp {
    "2027-03-20T03:00:00.000Z".parse().unwrap()
}

/// A run of `team/export` whose run id is `days` days before `now`, with a suffix.
pub(super) fn run(days: u64, suffix: u32) -> RunRef {
    let start = now().checked_sub(Duration::from_secs(days * DAY)).unwrap();
    RunRef {
        space: SpaceName::new("team").unwrap(),
        workflow: WorkflowName::new("export").unwrap(),
        run_id: RunId::new(start, suffix),
    }
}

/// The address of a run as the lines write it.
pub(super) fn text_of(run: &RunRef) -> String {
    format!("team/export/{}", run.run_id)
}

/// A finished run that ended when it began, at the time of its run id.
pub(super) fn finished(run: &RunRef) -> Result<RunStanding, StorageError> {
    Ok(RunStanding::Finished {
        status: RunStatus::Success,
        started_at: run.run_id.start(),
        ended_at: Some(run.run_id.start()),
    })
}

/// A page of these runs; `more` says whether a run folder follows.
pub(super) fn page(runs: &[RunRef], more: bool) -> Result<OldRuns, ListRunsError> {
    Ok(OldRuns {
        runs: runs.to_vec(),
        next: if more { runs.last().cloned() } else { None },
        foreign: ForeignEntries::default(),
    })
}

/// A weight of one entry that takes this much on disk.
pub(super) fn weight(on_disk: u64) -> TreeSize {
    TreeSize {
        bytes: on_disk / 2,
        on_disk,
        entries: 1,
    }
}

/// A removal that freed this much on disk.
pub(super) fn removed(on_disk: u64) -> Result<RunRemoval, PruneError> {
    Ok(RunRemoval::Removed {
        standing: RunStanding::Leftover,
        freed: weight(on_disk),
    })
}

/// A removal of logs that freed this much on disk.
pub(super) fn logs_removed(on_disk: u64) -> Result<LogsRemoval, PruneError> {
    Ok(LogsRemoval::Removed {
        freed: weight(on_disk),
    })
}

/// An error of the system, made by the test.
pub(super) fn refused() -> io::Error {
    io::Error::other("refused by the script of the test")
}

/// The settings of a scripted cleanup. The data root is a text that names nothing: with the
/// platform `Linux` the cleanup looks at no path, and the store is the script.
pub(super) fn rules(
    keep_logs_days: Option<u64>,
    keep_runs_days: Option<u64>,
    max_size_bytes: Option<u64>,
) -> PruneSettings {
    PruneSettings {
        data_root: "/a-data-root-that-only-the-script-serves".to_owned(),
        keep_logs: keep_logs_days.map(|days| Duration::from_secs(days * DAY)),
        keep_runs: keep_runs_days.map(|days| Duration::from_secs(days * DAY)),
        max_size_bytes,
    }
}

/// The context of a scripted cleanup: Linux, so nothing of the file system is looked at.
pub(super) fn context() -> PruneContext {
    PruneContext {
        now: now(),
        platform: Platform::Linux,
        user: 501,
        home: None,
        daemon_log: DaemonLogLimits::default(),
    }
}

/// What a scripted cleanup gave: its result, its lines and the calls of the store.
pub(super) struct Outcome {
    pub(super) result: Result<PruneReport, CleanupError>,
    pub(super) lines: Vec<String>,
    pub(super) calls: Vec<Call>,
}

impl Outcome {
    /// The report, whatever the end of the cleanup.
    pub(super) fn report(&self) -> &PruneReport {
        match &self.result {
            Ok(report) => report,
            Err(CleanupError::Stopped { report, .. } | CleanupError::Incomplete { report }) => {
                report
            }
            Err(other) => panic!("the cleanup gave no report: {other:?}"),
        }
    }

    /// How many lines begin with the text.
    pub(super) fn count(&self, beginning: &str) -> usize {
        self.lines
            .iter()
            .filter(|line| line.starts_with(beginning))
            .count()
    }

    /// The place of the one line that begins with the text.
    pub(super) fn place(&self, beginning: &str) -> usize {
        assert_eq!(
            self.count(beginning),
            1,
            "{beginning:?} in {:#?}",
            self.lines
        );
        self.lines
            .iter()
            .position(|line| line.starts_with(beginning))
            .unwrap()
    }
}

/// The lines of an output, which must end with a line feed.
pub(super) fn lines_of(out: &[u8]) -> Vec<String> {
    let text = std::str::from_utf8(out).unwrap();
    if text.is_empty() {
        return Vec::new();
    }
    assert!(text.ends_with('\n'), "{text:?}");
    text[..text.len() - 1]
        .split('\n')
        .map(str::to_owned)
        .collect()
}

/// Runs the cleanup over the script, on the platform `Linux`.
pub(super) fn clean(script: &Script, settings: &PruneSettings) -> Outcome {
    clean_with(script, settings, &context())
}

/// Runs the cleanup over the script with a context.
pub(super) fn clean_with(
    script: &Script,
    settings: &PruneSettings,
    context: &PruneContext,
) -> Outcome {
    let mut out = Vec::new();
    let result = ready(cleanup(script, settings, context, &mut out));
    Outcome {
        result,
        lines: lines_of(&out),
        calls: script.calls(),
    }
}
