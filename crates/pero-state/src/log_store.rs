//! The interface for step logs, and the values that pass through it.

use pero_contracts::api::{RunLogRequest, RunLogResponse};
use pero_contracts::step_log::LogPosition;

use crate::error::ReadLogError;

/// The most bytes of a log file that one call of `LogStore::read_log` reads while it looks
/// for entries: 64 MiB.
pub const LOG_SCAN_LIMIT: u64 = 67_108_864;

/// What one call read of a step log, and what it met beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRead {
    /// The entries, the position to go on from and the two flags, in the type that
    /// `run_log` answers with. It is the answer of the command only when `cut` is `false`.
    pub answer: RunLogResponse,
    /// `true` when the call stopped because it had read `LOG_SCAN_LIMIT` bytes of the file,
    /// and not because a limit of the request refused an entry or the log was read to its
    /// end or to its start. With `after`, `answer.next` is then where the call stopped and
    /// `answer.more` is `true`. Without `after`, entries that lie before the bytes that were
    /// read were not looked at.
    pub cut: bool,
    /// The lines of the file that the call passed over because they are no entries.
    pub damaged: DamagedLines,
}

/// The lines of a log file that are no entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DamagedLines {
    /// How many of them one call passed over. It stops at `u32::MAX`.
    pub count: u32,
    /// The position of one of them: the least. `None` exactly when `count` is 0.
    pub first: Option<LogPosition>,
}

/// The interface for step logs. A read: it needs no ownership and changes nothing.
pub trait LogStore {
    /// Reads the log of one attempt of one command of a run, as the command `run_log`
    /// asks for it: without `after` the last entries, with `after` the entries from that
    /// position on, with `search` only the lines that hold the text.
    ///
    /// A line of the file that is no entry is not an error of the call: it is counted in
    /// `damaged`.
    async fn read_log(&self, request: &RunLogRequest) -> Result<LogRead, ReadLogError>;
}
