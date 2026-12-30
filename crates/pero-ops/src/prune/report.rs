//! The report of a cleanup: the value that `prune` returns and the lines that it writes.

use std::error::Error;

use pero_contracts::Duration;
use pero_contracts::api::RunRef;
use pero_state::{BlockReason, ForeignEntries, RunStanding, TreeSize};

use super::error::FailureError;

/// The most runs that a report names, and the most failures that it holds.
pub const REPORT_NOTES_MAX: usize = 20;

/// What a cleanup did.
#[derive(Debug)]
pub struct PruneReport {
    /// What became of the log of the daemon. `NotKept` on Linux, always. On macOS
    /// `NotReached` until the trim has answered.
    pub daemon_log: DaemonLog,
    /// What the sweep removed.
    pub swept: Swept,
    /// What the time rules did; `None` when neither is set or the cleanup stopped before.
    pub by_age: Option<ByAge>,
    /// What the size rule did; `None` when it is not set or the cleanup stopped before the
    /// size was measured.
    pub by_size: Option<BySize>,
    /// What lies below `runs` and is not of the layout, as the first listing saw it.
    pub foreign: ForeignEntries,
    /// The first runs that were kept although a rule reached them and that a person
    /// should know of: at most `REPORT_NOTES_MAX`, each run once.
    pub noted: Vec<KeptRun>,
    /// The first failures that the cleanup went past: at most `REPORT_NOTES_MAX`.
    pub failures: Vec<FailureError>,
    /// How many failures the cleanup went past.
    pub failed: u64,
}

impl PruneReport {
    /// The weight of everything that was removed below the data root: by the sweep, by the
    /// time rules and by the size rule. The sums stop at the largest `u64`.
    pub fn freed(&self) -> TreeSize {
        let mut freed = self.swept.freed;
        if let Some(pass) = &self.by_age {
            add(&mut freed, pass.freed_runs);
            add(&mut freed, pass.freed_logs);
        }
        if let Some(pass) = &self.by_size {
            add(&mut freed, pass.freed);
        }
        freed
    }

    /// The space that the cleanup freed, in bytes: `freed().on_disk`, and for a log of the
    /// daemon that was trimmed, the bytes it lost.
    pub fn freed_bytes(&self) -> u64 {
        let trimmed = match self.daemon_log {
            DaemonLog::Trimmed { before, after } => before.saturating_sub(after),
            _ => 0,
        };
        self.freed().on_disk.saturating_add(trimmed)
    }

    /// Whether nothing failed and the size rule is met or not set.
    pub fn is_complete(&self) -> bool {
        self.failed == 0 && self.by_size.is_none_or(|pass| pass.met)
    }
}

/// Adds a weight to a sum. The sums stop at the largest `u64`.
pub(crate) fn add(sum: &mut TreeSize, weight: TreeSize) {
    sum.bytes = sum.bytes.saturating_add(weight.bytes);
    sum.on_disk = sum.on_disk.saturating_add(weight.on_disk);
    sum.entries = sum.entries.saturating_add(weight.entries);
}

/// What became of the log of the daemon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DaemonLog {
    /// The system keeps the log of the daemon (Linux): nothing was looked at.
    NotKept,
    /// Nothing is at the path.
    Absent,
    /// The file has `bytes` bytes, which is no more than the bound: nothing was changed.
    Within {
        /// The length of the file.
        bytes: u64,
    },
    /// The head of the file was cut off: it had `before` bytes and has `after`.
    Trimmed {
        /// The length of the file before the cut.
        before: u64,
        /// The length of the file after the cut.
        after: u64,
    },
    /// The file was not trimmed; the failure is in `failures`.
    Refused,
    /// On macOS, the cleanup stopped before it looked at the file.
    NotReached,
}

/// What a sweep removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Swept {
    /// Parked folders that were removed.
    pub parked: u32,
    /// Temporary files of markers that were removed.
    pub temporary: u32,
    /// The weight of everything that was removed.
    pub freed: TreeSize,
    /// Entries that the sweep could not remove and went past.
    pub failed: u32,
}

/// The runs that a pass met and kept, by the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeptCounts {
    /// Runs with a marker.
    pub active: u64,
    /// Runs that are not finished and have no marker.
    pub unfinished: u64,
    /// Runs that are blocked.
    pub blocked: u64,
    /// Run folders without a usable run state that no rule may remove yet.
    pub unusable: u64,
}

/// What the time rules did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ByAge {
    /// Runs that were examined.
    pub visited: u64,
    /// Run folders that were removed.
    pub runs: u64,
    /// Runs that lost at least one log.
    pub logs: u64,
    /// The weight of the run folders that were removed.
    pub freed_runs: TreeSize,
    /// The weight of the logs that were removed.
    pub freed_logs: TreeSize,
    /// The runs that the pass met and kept.
    pub kept: KeptCounts,
}

/// What the size rule did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BySize {
    /// The rule, in bytes.
    pub limit: u64,
    /// The size of everything below `runs` when the pass began.
    pub before: TreeSize,
    /// Runs that were offered to the removal.
    pub visited: u64,
    /// Run folders that were removed.
    pub runs: u64,
    /// Their weight.
    pub freed: TreeSize,
    /// The estimate at the end: `before.on_disk` minus `freed.on_disk`.
    pub after: u64,
    /// Whether `after` is no more than `limit`.
    pub met: bool,
    /// Whether the pass ended because a run of its listing was gone: somebody else removes
    /// at the same time, and the rule is left to that cleanup. `met` is then false.
    pub yielded: bool,
    /// The runs that the pass met and kept.
    pub kept: KeptCounts,
}

/// A run that was kept, and how it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptRun {
    /// The run.
    pub run: RunRef,
    /// How it stood when it was kept.
    pub standing: RunStanding,
}

/// The address of a run in a line and in a message: the space, the workflow and the run id,
/// joined by `/`.
pub(crate) fn address(run: &RunRef) -> String {
    format!("{}/{}/{}", run.space, run.workflow, run.run_id)
}

/// The message of an error and after it the message of every cause down its chain of
/// sources, each joined to the one before by `: `.
pub(crate) fn chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(error) = cause {
        text.push_str(": ");
        text.push_str(&error.to_string());
        cause = error.source();
    }
    text
}

/// A line as it is handed to the writer: every control character written as U+FFFD, and one
/// line feed at the end.
pub(crate) fn line(text: &str) -> String {
    let mut line: String = text
        .chars()
        .map(|character| {
            if character.is_control() {
                '\u{fffd}'
            } else {
                character
            }
        })
        .collect();
    line.push('\n');
    line
}

/// A rule in line 2: the duration, or `none`.
fn rule(rule: Option<Duration>) -> String {
    rule.map_or_else(|| "none".to_owned(), |length| length.to_string())
}

/// Line 1.
pub(crate) fn head_line(data_root: &str, now: pero_contracts::Timestamp) -> String {
    format!("cleanup of {data_root} at {now}")
}

/// Line 2.
pub(crate) fn rules_line(
    keep_logs: Option<Duration>,
    keep_runs: Option<Duration>,
    max_size_bytes: Option<u64>,
) -> String {
    format!(
        "rules: keep_logs={} keep_runs={} max_size_bytes={}",
        rule(keep_logs),
        rule(keep_runs),
        max_size_bytes.map_or_else(|| "none".to_owned(), |bytes| bytes.to_string())
    )
}

/// Line 3, for an answer of the trim. Linux and a cleanup that did not reach the file have
/// no such line.
pub(crate) fn daemon_log_line(log: DaemonLog) -> Option<String> {
    match log {
        DaemonLog::NotKept | DaemonLog::NotReached => None,
        DaemonLog::Absent => Some("daemon log: none".to_owned()),
        DaemonLog::Within { bytes } => Some(format!("daemon log: {bytes} bytes, not trimmed")),
        DaemonLog::Trimmed { before, after } => Some(format!(
            "daemon log: trimmed from {before} to {after} bytes"
        )),
        DaemonLog::Refused => Some("daemon log: not trimmed".to_owned()),
    }
}

/// Line 4.
pub(crate) fn swept_line(swept: &Swept) -> String {
    format!(
        "swept: parked={} temporary={} freed={} failed={}",
        swept.parked, swept.temporary, swept.freed.on_disk, swept.failed
    )
}

/// The four counts of the runs that a pass kept, as lines 5 and 6 end.
fn kept_text(kept: &KeptCounts) -> String {
    format!(
        "active={} unfinished={} blocked={} unusable={}",
        kept.active, kept.unfinished, kept.blocked, kept.unusable
    )
}

/// Line 5.
pub(crate) fn by_age_line(pass: &ByAge) -> String {
    format!(
        "by age: visited={} runs={} logs={} freed={} {}",
        pass.visited,
        pass.runs,
        pass.logs,
        pass.freed_runs
            .on_disk
            .saturating_add(pass.freed_logs.on_disk),
        kept_text(&pass.kept)
    )
}

/// Line 6.
pub(crate) fn by_size_line(pass: &BySize) -> String {
    format!(
        "by size: limit={} before={} visited={} runs={} freed={} after={} met={} {}",
        pass.limit,
        pass.before.on_disk,
        pass.visited,
        pass.runs,
        pass.freed.on_disk,
        pass.after,
        if pass.met { "yes" } else { "no" },
        kept_text(&pass.kept)
    )
}

/// Line 7, when something lies below `runs` that is not of the layout.
pub(crate) fn foreign_line(foreign: &ForeignEntries) -> Option<String> {
    (foreign.count > 0).then(|| {
        format!(
            "foreign: entries={} first={}",
            foreign.count,
            foreign.first.as_deref().unwrap_or_default()
        )
    })
}

/// Line 8.
pub(crate) fn failures_line(failed: u64) -> String {
    format!("failures: {failed}")
}

/// Line 9.
pub(crate) fn freed_line(bytes: u64) -> String {
    format!("freed: {bytes} bytes")
}

/// The line of a cleanup that stopped.
pub(crate) fn stopped_line(error: &dyn Error) -> String {
    format!("stopped: {}", chain(error))
}

/// The line of a failure that enters the report.
pub(crate) fn failure_line(error: &FailureError) -> String {
    format!("failure: {}", chain(error))
}

/// The line of a size pass that met a run that was gone.
pub(crate) fn yielded_line(run: &RunRef) -> String {
    format!(
        "yielded: {}: gone since it was listed; the size rule is left to the cleanup that removes at the same time",
        address(run)
    )
}

/// The line of a run that enters `noted`; `None` for a standing that is never noted.
pub(crate) fn kept_line(run: &RunRef, standing: &RunStanding) -> Option<String> {
    let reason = match standing {
        RunStanding::Unfinished { status } => {
            format!("not finished ({status}) and without a marker")
        }
        RunStanding::Blocked { path, reason } => {
            let what = match reason {
                BlockReason::NotAFolder => "not a folder",
                BlockReason::NotAFile => "not a regular file",
                BlockReason::NewerFormat => "a format that this version of Pero does not read",
                BlockReason::Misplaced => "the run state of another run",
            };
            format!("blocked by {path}: {what}")
        }
        RunStanding::Leftover => "no run state".to_owned(),
        RunStanding::Damaged { .. } => "a run state that cannot be read".to_owned(),
        RunStanding::Absent | RunStanding::Marked | RunStanding::Finished { .. } => return None,
    };
    Some(format!("kept: {}: {reason}", address(run)))
}
