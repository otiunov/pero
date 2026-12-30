//! The log command: the request, the answer and the limits of an answer.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::access::AccessLevel;
use super::command::Command;
use super::error::ApiError;
use super::requests::rule_broken;
use crate::ids::{RunId, SpaceName, WorkflowName};
use crate::state::StepKey;
use crate::step_log::{LINE_PREFIX_LEN, LogEntry, LogPosition};

/// The number of entries in an answer of `run_log` when the request names none.
pub const DEFAULT_LOG_LIMIT: u32 = 200;
/// The most entries in an answer of `run_log`.
pub const MAX_LOG_LIMIT: u32 = 1_000;
/// The number of bytes of log in an answer of `run_log` when the request names none.
pub const DEFAULT_LOG_BYTES: u32 = 262_144;
/// The most bytes of log in an answer of `run_log`.
pub const MAX_LOG_BYTES: u32 = 1_048_576;

/// The bytes of the line of a note without its two numbers: the timestamp, ` gap bytes=`,
/// ` lines=` and the line feed.
const GAP_FIXED_LEN: u64 = 43;

/// Reads the log of one attempt of a step. Without `after` the answer holds the end of the
/// log; with `after` it holds the entries from that position on, which is how a log is followed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("dependentRequired" = {"after": ["attempt"]}))]
pub struct RunLogRequest {
    /// The space of the workflow.
    pub space: SpaceName,
    /// The name of the workflow.
    pub workflow: WorkflowName,
    /// The run.
    pub run_id: RunId,
    /// The step: a step id, or the key of a command of a hook or of a notification, such as
    /// `on_failure.0`.
    pub step: StepKey,
    /// The number of the attempt. Without it: the latest attempt of the step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("maximum" = u32::MAX))]
    pub attempt: Option<u32>,
    /// A position in the log: the `next` of the answer before, or `0` for the start of the
    /// log. Needs `attempt`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<LogPosition>,
    /// Only the lines whose text contains this text, exactly as written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("minLength" = 1))]
    pub search: Option<String>,
    /// The most entries in one answer: 200 when left out, and at most 1000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("maximum" = u32::MAX))]
    pub limit: Option<NonZeroU32>,
    /// The most bytes of log in one answer, counted as in the log file: 262144 when left
    /// out, and at most 1048576. The first entry is returned even when it is larger.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("maximum" = u32::MAX))]
    pub max_bytes: Option<NonZeroU32>,
}

impl Command for RunLogRequest {
    type Response = RunLogResponse;
    const NAME: &'static str = "run_log";
    const READ_ONLY: bool = true;
    const LEVEL: AccessLevel = AccessLevel::Reader;

    fn space(&self) -> Option<&SpaceName> {
        Some(&self.space)
    }

    fn validate(&self) -> Result<(), ApiError> {
        if self.after.is_some() && self.attempt.is_none() {
            return Err(rule_broken::<Self>(
                "the member after needs the member attempt",
            ));
        }
        if self.search.as_deref() == Some("") {
            return Err(rule_broken::<Self>("the member search is empty"));
        }
        Ok(())
    }
}

/// One entry of a log with its position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LogItem {
    /// The position of the entry in the log. A note about a dropped middle has the position
    /// of the first dropped entry.
    pub position: LogPosition,
    /// The entry: a line of output or a part of one, or the note.
    pub entry: LogEntry,
}

/// The answer of `run_log`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunLogResponse {
    /// The number of the attempt whose log was read.
    pub attempt: u32,
    /// The entries, in the order of the log.
    pub entries: Vec<LogItem>,
    /// The position to send as `after` in order to read on: the end of the log, as it was
    /// read, when `more` is false, and otherwise the position at which the answer stopped.
    pub next: LogPosition,
    /// True when the answer stopped before the daemon had read the log to its end: read on
    /// with `next` as `after`. Either a limit of the request refused the entry at `next`, or
    /// the daemon had read as much of the log as one answer may read; the answer can then
    /// hold few entries or none, and an entry need not follow `next`.
    pub more: bool,
    /// True when the attempt had ended before the log was read. With `more` false, the
    /// answer then reaches the end of the whole log, and nothing will be added to it.
    pub ended: bool,
}

/// The number of decimal digits of a number: 1 for 0.
fn decimal_digits(number: u64) -> u64 {
    u64::from(number.checked_ilog10().unwrap_or(0)).saturating_add(1)
}

/// The number of bytes that an entry takes in a log file, with its line feed.
///
/// The formula holds for every entry, also for one that `LogEntry::encode` refuses.
pub fn log_entry_bytes(entry: &LogEntry) -> u64 {
    match entry {
        LogEntry::Line(line) => u64::try_from(line.text.len())
            .unwrap_or(u64::MAX)
            .saturating_add(u64::try_from(LINE_PREFIX_LEN).unwrap_or(u64::MAX))
            .saturating_add(1),
        LogEntry::Gap(gap) => GAP_FIXED_LEN
            .saturating_add(decimal_digits(gap.bytes))
            .saturating_add(decimal_digits(gap.lines)),
    }
}

/// Counts the entries and the bytes of one answer against the two limits of a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogBudget {
    limit: u32,
    max_bytes: u32,
    entries: u32,
    bytes: u64,
    /// True after `take` refused an entry: the answer has ended.
    closed: bool,
}

impl LogBudget {
    /// A budget with nothing taken. A limit that is `None` is the default, and a limit above
    /// the maximum is the maximum.
    pub fn new(limit: Option<NonZeroU32>, max_bytes: Option<NonZeroU32>) -> LogBudget {
        LogBudget {
            limit: limit.map_or(DEFAULT_LOG_LIMIT, |limit| limit.get().min(MAX_LOG_LIMIT)),
            max_bytes: max_bytes.map_or(DEFAULT_LOG_BYTES, |bytes| bytes.get().min(MAX_LOG_BYTES)),
            entries: 0,
            bytes: 0,
            closed: false,
        }
    }

    /// `LogBudget::new(request.limit, request.max_bytes)`.
    pub fn of(request: &RunLogRequest) -> LogBudget {
        LogBudget::new(request.limit, request.max_bytes)
    }

    /// The most entries.
    pub fn limit(&self) -> u32 {
        self.limit
    }

    /// The most bytes.
    pub fn max_bytes(&self) -> u32 {
        self.max_bytes
    }

    /// How many entries were taken.
    pub fn entries(&self) -> u32 {
        self.entries
    }

    /// How many bytes the taken entries have.
    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    /// Takes the entry into the answer when it fits, and says whether it did.
    ///
    /// The first entry offered is always taken, also when it is larger than `max_bytes()`.
    /// After the first entry that does not fit, no entry is taken any more, also one that
    /// would fit: an answer is a part of the log without holes.
    pub fn take(&mut self, entry: &LogEntry) -> bool {
        if self.closed {
            return false;
        }
        let total = self.bytes.saturating_add(log_entry_bytes(entry));
        let fits =
            self.entries < self.limit && (self.entries == 0 || total <= u64::from(self.max_bytes));
        if fits {
            self.entries = self.entries.saturating_add(1);
            self.bytes = total;
        } else {
            self.closed = true;
        }
        fits
    }
}
