//! The cleanup itself: the trim of the log of the daemon, the sweep, the walk of the time
//! rules and the walk of the size rule, with the lines of the report.
//!
//! Everything here is written against the interface for the cleanup alone. A removal is one
//! call of the store, which examines the run again by itself, so nothing that a walk learned
//! earlier can lead a removal to a run that may not go.

use std::io::Write;

use pero_contracts::api::RunRef;
use pero_contracts::{Duration, Timestamp};
use pero_platform::Platform;
use pero_state::{
    ForeignEntries, LogsRemoval, OLD_RUNS_MAX, OldRuns, OldRunsQuery, PruneError, PruneStore,
    RunRemoval, RunStanding, TreeSize,
};

use super::PruneContext;
use super::daemon_log::{daemon_log_path, trim};
use super::error::{CleanupError, FailureError, StopError};
use super::report::{
    self, ByAge, BySize, DaemonLog, KeptCounts, KeptRun, PruneReport, REPORT_NOTES_MAX, Swept,
};
use super::settings::PruneSettings;

/// Runs a cleanup over a store whose data root passed the checks, and writes its report.
pub(crate) async fn cleanup<S: PruneStore>(
    store: &S,
    settings: &PruneSettings,
    context: &PruneContext,
    out: &mut dyn Write,
) -> Result<PruneReport, CleanupError> {
    let mut work = Work {
        report: PruneReport {
            daemon_log: match context.platform {
                Platform::Linux => DaemonLog::NotKept,
                Platform::Macos => DaemonLog::NotReached,
            },
            swept: Swept::default(),
            by_age: None,
            by_size: None,
            foreign: ForeignEntries::default(),
            noted: Vec::new(),
            failures: Vec::new(),
            failed: 0,
        },
        out,
        listed: false,
        now: context.now,
    };
    match work.steps(store, settings, context).await {
        Ok(()) => {
            if work.report.is_complete() {
                Ok(work.report)
            } else {
                Err(CleanupError::Incomplete {
                    report: Box::new(work.report),
                })
            }
        }
        Err(source) => {
            // Unless the output failed, the report ends with why the cleanup stopped and
            // with what it had freed. The cause of the stop stays the answer of the call
            // also when one of these two lines cannot be written.
            if !matches!(source, StopError::Output(_)) {
                let stopped = report::stopped_line(&source);
                let freed = report::freed_line(work.report.freed_bytes());
                let _ = work.last_lines(&stopped, &freed);
            }
            Err(CleanupError::Stopped {
                source,
                report: Box::new(work.report),
            })
        }
    }
}

/// A cleanup in work: what it did so far, and where its lines go.
struct Work<'a> {
    report: PruneReport,
    out: &'a mut dyn Write,
    /// Whether the cleanup got an answer of `old_runs` already.
    listed: bool,
    now: Timestamp,
}

/// Whether the moment is past the length at `now`.
fn past(moment: Timestamp, length: Duration, now: Timestamp) -> bool {
    moment.checked_add(length).is_some_and(|end| end <= now)
}

/// Whether an answer of a removal ends the cleanup: the store refuses the user, or lost its
/// thread.
fn stops(error: &PruneError) -> bool {
    matches!(
        error,
        PruneError::NotOwner { .. } | PruneError::Worker { .. }
    )
}

impl Work<'_> {
    /// Hands one line to the writer, whole.
    fn write(&mut self, text: &str) -> Result<(), StopError> {
        self.out
            .write_all(report::line(text).as_bytes())
            .map_err(StopError::Output)
    }

    /// The two lines that end the report of a cleanup that stopped.
    fn last_lines(&mut self, stopped: &str, freed: &str) -> Result<(), StopError> {
        self.write(stopped)?;
        self.write(freed)?;
        self.flush()
    }

    fn flush(&mut self) -> Result<(), StopError> {
        self.out.flush().map_err(StopError::Output)
    }

    /// Counts a failure, and names it while the report has room.
    fn failure(&mut self, error: FailureError) -> Result<(), StopError> {
        self.report.failed = self.report.failed.saturating_add(1);
        self.name_failure(error)
    }

    /// Lets a failure enter the report, with its line, unless the list is full.
    fn name_failure(&mut self, error: FailureError) -> Result<(), StopError> {
        if self.report.failures.len() >= REPORT_NOTES_MAX {
            return Ok(());
        }
        let text = report::failure_line(&error);
        self.report.failures.push(error);
        self.write(&text)
    }

    /// Counts a run as kept by its standing, in the counts of the pass that met it, and
    /// notes it when a person should know of it.
    fn keep(
        &mut self,
        counts: &mut KeptCounts,
        run: &RunRef,
        standing: RunStanding,
    ) -> Result<(), StopError> {
        match standing {
            RunStanding::Marked => {
                counts.active = counts.active.saturating_add(1);
                return Ok(());
            }
            RunStanding::Unfinished { .. } => {
                counts.unfinished = counts.unfinished.saturating_add(1);
            }
            RunStanding::Blocked { .. } => counts.blocked = counts.blocked.saturating_add(1),
            RunStanding::Leftover | RunStanding::Damaged { .. } => {
                counts.unusable = counts.unusable.saturating_add(1);
            }
            RunStanding::Absent | RunStanding::Finished { .. } => return Ok(()),
        }
        if self.report.noted.len() >= REPORT_NOTES_MAX
            || self.report.noted.iter().any(|noted| noted.run == *run)
        {
            return Ok(());
        }
        let text = report::kept_line(run, &standing);
        self.report.noted.push(KeptRun {
            run: run.clone(),
            standing,
        });
        match text {
            Some(text) => self.write(&text),
            None => Ok(()),
        }
    }

    /// Takes an answer of `old_runs`: the first one of the cleanup says what is foreign.
    fn listing(&mut self, page: &OldRuns) {
        if !self.listed {
            self.listed = true;
            self.report.foreign = page.foreign.clone();
        }
    }

    /// The parts of a cleanup, in their order.
    async fn steps<S: PruneStore>(
        &mut self,
        store: &S,
        settings: &PruneSettings,
        context: &PruneContext,
    ) -> Result<(), StopError> {
        self.write(&report::head_line(&settings.data_root, context.now))?;
        self.write(&report::rules_line(
            settings.keep_logs,
            settings.keep_runs,
            settings.max_size_bytes,
        ))?;

        self.daemon_log(settings, context)?;
        self.sweep(store).await?;

        let shortest = match (settings.keep_logs, settings.keep_runs) {
            (Some(logs), Some(runs)) => Some(logs.min(runs)),
            (logs, runs) => logs.or(runs),
        };
        if let Some(shortest) = shortest {
            self.by_age(store, settings, shortest).await?;
        }
        if let Some(limit) = settings.max_size_bytes {
            self.by_size(store, limit).await?;
        }

        if let Some(text) = report::foreign_line(&self.report.foreign) {
            self.write(&text)?;
        }
        if self.report.failed > 0 {
            self.write(&report::failures_line(self.report.failed))?;
        }
        self.write(&report::freed_line(self.report.freed_bytes()))?;
        self.flush()
    }

    /// The log of the daemon, which only macOS keeps in the data root.
    fn daemon_log(
        &mut self,
        settings: &PruneSettings,
        context: &PruneContext,
    ) -> Result<(), StopError> {
        match context.platform {
            Platform::Linux => return Ok(()),
            Platform::Macos => {}
        }
        let path = daemon_log_path(&settings.data_root);
        match trim(&path, context.daemon_log, context.user) {
            Ok(log) => self.report.daemon_log = log,
            Err(error) => {
                self.report.daemon_log = DaemonLog::Refused;
                self.failure(error.into())?;
            }
        }
        match report::daemon_log_line(self.report.daemon_log) {
            Some(text) => self.write(&text),
            None => Ok(()),
        }
    }

    /// What an earlier cleanup renamed and did not finish removing.
    async fn sweep<S: PruneStore>(&mut self, store: &S) -> Result<(), StopError> {
        let sweep = store.sweep_leftovers(self.now).await?;
        self.report.swept = Swept {
            parked: sweep.parked,
            temporary: sweep.temporary,
            freed: sweep.freed,
            failed: sweep.failed,
        };
        self.report.failed = self.report.failed.saturating_add(u64::from(sweep.failed));
        if sweep.failed > 0
            && let Some(source) = sweep.first_failure
        {
            self.name_failure(FailureError::Sweep {
                failed: sweep.failed,
                source,
            })?;
        }
        let text = report::swept_line(&self.report.swept);
        self.write(&text)
    }

    /// The time rules: the walk, and its line when it reached its end. The report holds the
    /// counts of a walk that stopped as well.
    async fn by_age<S: PruneStore>(
        &mut self,
        store: &S,
        settings: &PruneSettings,
        shortest: Duration,
    ) -> Result<(), StopError> {
        let mut pass = ByAge::default();
        let walked = self.walk_by_age(store, settings, shortest, &mut pass).await;
        self.report.by_age = Some(pass);
        walked?;
        self.write(&report::by_age_line(&pass))
    }

    /// The walk of the time rules: from the oldest run to the first whose id is too young
    /// for the shortest rule.
    async fn walk_by_age<S: PruneStore>(
        &mut self,
        store: &S,
        settings: &PruneSettings,
        shortest: Duration,
        pass: &mut ByAge,
    ) -> Result<(), StopError> {
        let now = self.now;
        let mut query = OldRunsQuery {
            after: None,
            limit: OLD_RUNS_MAX,
        };
        loop {
            let page = store.old_runs(&query).await?;
            self.listing(&page);
            for run in &page.runs {
                let created = run.run_id.start();
                if !past(created, shortest, now) {
                    return Ok(());
                }
                pass.visited = pass.visited.saturating_add(1);
                let standing = match store.run_standing(run).await {
                    Ok(standing) => standing,
                    Err(source) => {
                        self.failure(FailureError::Standing {
                            run: run.clone(),
                            source,
                        })?;
                        continue;
                    }
                };
                match standing {
                    RunStanding::Finished {
                        started_at,
                        ended_at,
                        ..
                    } => {
                        let end = ended_at.unwrap_or(started_at);
                        let under = |rule: Option<Duration>| {
                            rule.is_some_and(|rule| {
                                past(created, rule, now) && past(end, rule, now)
                            })
                        };
                        if under(settings.keep_runs) {
                            self.remove_by_age(store, run, pass).await?;
                        } else if under(settings.keep_logs) {
                            self.remove_logs(store, run, pass).await?;
                        }
                    }
                    RunStanding::Leftover | RunStanding::Damaged { .. } => {
                        if settings
                            .keep_runs
                            .is_some_and(|rule| past(created, rule, now))
                        {
                            self.remove_by_age(store, run, pass).await?;
                        } else {
                            self.keep(&mut pass.kept, run, standing)?;
                        }
                    }
                    RunStanding::Marked
                    | RunStanding::Unfinished { .. }
                    | RunStanding::Blocked { .. } => self.keep(&mut pass.kept, run, standing)?,
                    RunStanding::Absent => {}
                }
            }
            match page.next {
                Some(next) => query.after = Some(next),
                None => return Ok(()),
            }
        }
    }

    /// Hands a run that fell under `keep_runs` to its removal.
    async fn remove_by_age<S: PruneStore>(
        &mut self,
        store: &S,
        run: &RunRef,
        pass: &mut ByAge,
    ) -> Result<(), StopError> {
        match store.remove_run(run, self.now).await {
            Ok(RunRemoval::Removed { freed, .. }) => {
                pass.runs = pass.runs.saturating_add(1);
                report::add(&mut pass.freed_runs, freed);
                Ok(())
            }
            Ok(RunRemoval::Kept(standing)) => self.keep(&mut pass.kept, run, standing),
            Err(error) if stops(&error) => Err(error.into()),
            Err(source) => self.failure(FailureError::Run {
                run: run.clone(),
                source,
            }),
        }
    }

    /// Hands a run that fell under `keep_logs` alone to the removal of its logs.
    async fn remove_logs<S: PruneStore>(
        &mut self,
        store: &S,
        run: &RunRef,
        pass: &mut ByAge,
    ) -> Result<(), StopError> {
        match store.remove_run_logs(run).await {
            Ok(LogsRemoval::Removed { freed }) => {
                if freed.entries > 0 {
                    pass.logs = pass.logs.saturating_add(1);
                    report::add(&mut pass.freed_logs, freed);
                }
                Ok(())
            }
            Ok(LogsRemoval::Kept(standing)) => self.keep(&mut pass.kept, run, standing),
            Err(error) if stops(&error) => Err(error.into()),
            Err(source) => self.failure(FailureError::Logs {
                run: run.clone(),
                source,
            }),
        }
    }

    /// The size rule: the first listing, the one measurement, the walk, and its line when
    /// it reached its end. The size is measured behind the first listing, so that a run that
    /// somebody else removes during the measurement is met as gone. The pass has begun when
    /// the size is known: from then on the report holds its counts, also when it stops.
    async fn by_size<S: PruneStore>(&mut self, store: &S, limit: u64) -> Result<(), StopError> {
        let page = store
            .old_runs(&OldRunsQuery {
                after: None,
                limit: OLD_RUNS_MAX,
            })
            .await?;
        self.listing(&page);
        let before = store.runs_size().await?;
        let mut pass = BySize {
            limit,
            before,
            visited: 0,
            runs: 0,
            freed: TreeSize::default(),
            after: before.on_disk,
            met: before.on_disk <= limit,
            yielded: false,
            kept: KeptCounts::default(),
        };
        let walked = self.walk_by_size(store, page, &mut pass).await;
        self.report.by_size = Some(pass);
        walked?;
        self.write(&report::by_size_line(&pass))
    }

    /// The walk of the size rule: whole runs from the oldest, whatever their age, until the
    /// estimate is within the rule.
    async fn walk_by_size<S: PruneStore>(
        &mut self,
        store: &S,
        mut page: OldRuns,
        pass: &mut BySize,
    ) -> Result<(), StopError> {
        let now = self.now;
        loop {
            for run in &page.runs {
                if pass.met {
                    return Ok(());
                }
                pass.visited = pass.visited.saturating_add(1);
                match store.remove_run(run, now).await {
                    Ok(RunRemoval::Removed { freed, .. }) => {
                        pass.runs = pass.runs.saturating_add(1);
                        report::add(&mut pass.freed, freed);
                        pass.after = pass.after.saturating_sub(freed.on_disk);
                        pass.met = pass.after <= pass.limit;
                    }
                    Ok(RunRemoval::Kept(RunStanding::Absent)) => {
                        // A run of the listing is gone: somebody else removes below `runs`
                        // at this time. The rule is left to that cleanup, and the pass calls
                        // no method of the store any more.
                        pass.yielded = true;
                        return self.write(&report::yielded_line(run));
                    }
                    Ok(RunRemoval::Kept(standing)) => self.keep(&mut pass.kept, run, standing)?,
                    Err(error) if stops(&error) => return Err(error.into()),
                    Err(source) => self.failure(FailureError::Run {
                        run: run.clone(),
                        source,
                    })?,
                }
            }
            if pass.met {
                return Ok(());
            }
            let Some(next) = page.next.take() else {
                return Ok(());
            };
            page = store
                .old_runs(&OldRunsQuery {
                    after: Some(next),
                    limit: OLD_RUNS_MAX,
                })
                .await?;
        }
    }
}
