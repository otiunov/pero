//! `run_log` of the stub, in memory, and the check of the logs of a seed.
//!
//! A log is the list of entries that a test stated for one attempt. The command is the read
//! of the state store of the daemon, repeated over that list: it chooses the attempt, gives
//! every entry the position that it would have in a log file, and answers with the end of
//! the log, or with the entries from a position on, within one `LogBudget`. It writes no
//! file, keeps no header and calls nothing of the state store.
//!
//! A read from a position on examines a bounded window of entries and ends an answer as
//! refused, as the end or as cut. Only a search can be cut, because without one the budget
//! refuses an entry inside the window; a read of the end of the log is never cut.
//!
//! The check of a seed refuses the logs that no log file can be: an entry that
//! `LogEntry::encode` refuses, a second note, and an end beyond the largest position. So
//! every log of a stub has distinct, rising positions that fit a `u64`, and the command has
//! no answer `internal`.

use pero_contracts::api::{
    ApiError, Caller, ErrorCode, Handle, LogBudget, LogItem, RunLogRequest, RunLogResponse, RunRef,
    log_entry_bytes,
};
use pero_contracts::state::StepKey;
use pero_contracts::step_log::{LogEncodeError, LogEntry, LogPosition};

use super::{RUN_LOG_SLACK, RunSeed, RunSlot, SeedError, Stub, run_key};

/// The largest end that a log may have: one below the largest position, so that the end is
/// a position that a request can still be told from a position beyond it.
const LARGEST_END: u128 = 18_446_744_073_709_551_614;

/// Why the log that a seed states for an attempt is refused. It names the place and holds
/// numbers only, never the text of an entry.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SeedLogError {
    /// An entry is one that `LogEntry::encode` refuses.
    #[error(
        "the entry {index} of the log of the attempt {attempt} of the step {step} cannot be written to a log"
    )]
    Entry {
        /// The command whose attempt has the log.
        step: StepKey,
        /// The number of the attempt.
        attempt: u32,
        /// The place of the entry in the log, counted from 0.
        index: usize,
        /// Why the entry cannot be written.
        #[source]
        source: LogEncodeError,
    },

    /// The log has a note already.
    #[error(
        "the entry {index} of the log of the attempt {attempt} of the step {step} is a second note"
    )]
    SecondNote {
        /// The command whose attempt has the log.
        step: StepKey,
        /// The number of the attempt.
        attempt: u32,
        /// The place of the second note in the log, counted from 0.
        index: usize,
    },

    /// The end of the log is not below the largest position.
    #[error("the log of the attempt {attempt} of the step {step} ends beyond the largest position")]
    End {
        /// The command whose attempt has the log.
        step: StepKey,
        /// The number of the attempt.
        attempt: u32,
    },
}

/// How far an entry moves the position of the entry after it: a line by its bytes in a file,
/// and the note by the bytes that were dropped, because the note takes no room of its own.
fn advance(entry: &LogEntry) -> u64 {
    match entry {
        LogEntry::Line(_) => log_entry_bytes(entry),
        LogEntry::Gap(gap) => gap.bytes,
    }
}

/// The check of one log: every entry in order, then the end.
fn check_log(step: &StepKey, attempt: u32, entries: &[LogEntry]) -> Result<(), SeedLogError> {
    let mut scratch = Vec::new();
    let mut noted = false;
    let mut end: u128 = 0;
    for (index, entry) in entries.iter().enumerate() {
        scratch.clear();
        if let Err(source) = entry.encode(&mut scratch) {
            return Err(SeedLogError::Entry {
                step: step.clone(),
                attempt,
                index,
                source,
            });
        }
        if matches!(entry, LogEntry::Gap(_)) {
            if noted {
                return Err(SeedLogError::SecondNote {
                    step: step.clone(),
                    attempt,
                    index,
                });
            }
            noted = true;
        }
        // Without a bound: a log has one note, so the sum stays far below the largest `u128`
        // for every number of lines that a memory holds.
        end = end.saturating_add(u128::from(advance(entry)));
    }
    if end > LARGEST_END {
        return Err(SeedLogError::End {
            step: step.clone(),
            attempt,
        });
    }
    Ok(())
}

/// Step 8 of the check of a seed, for one run: the log of every attempt of every command
/// that has a state, in the order of `StepKey` and then in the order of the attempts. An
/// attempt with a missing log has nothing to check.
pub(super) fn check_logs(run: &RunSeed) -> Result<(), SeedError> {
    for step in run.step_seeds() {
        for seeded in step.attempts() {
            let Some(entries) = seeded.log() else {
                continue;
            };
            if let Err(source) = check_log(step.key(), seeded.attempt().number, entries) {
                let RunRef {
                    space,
                    workflow,
                    run_id,
                } = run.run_ref();
                return Err(SeedError::RunLog {
                    space,
                    workflow,
                    run_id,
                    source: Box::new(source),
                });
            }
        }
    }
    Ok(())
}

/// The positions of a log: the one of every entry and, as the last value, the end. A log
/// with no entry has the one value 0. The values rise strictly and fit a `u64` for a log
/// that the check accepted.
fn positions(entries: &[LogEntry]) -> Vec<u64> {
    let mut all = Vec::with_capacity(entries.len().saturating_add(1));
    let mut position: u64 = 0;
    all.push(position);
    for entry in entries {
        position = position.saturating_add(advance(entry));
        all.push(position);
    }
    all
}

/// Where a read from the position `after` starts: the index of the entry at that position,
/// the index of the note when the position lies inside the dropped middle, or the number of
/// entries for the end of the log. `None` when `after` is no position of the log: inside an
/// entry, or beyond the end.
fn start_of(entries: &[LogEntry], positions: &[u64], after: u64) -> Option<usize> {
    match positions.binary_search(&after) {
        Ok(index) => Some(index),
        Err(following) => {
            // `after` lies between the positions of the entry before `following` and of what
            // comes after it. Beyond the end there is no such pair.
            let index = following.checked_sub(1)?;
            match entries.get(index)? {
                LogEntry::Gap(_) => Some(index),
                LogEntry::Line(_) => None,
            }
        }
    }
}

/// True when the read offers the entry to the budget: the note always, and a line when
/// there is no search or its text holds the search text.
fn offered(entry: &LogEntry, search: Option<&str>) -> bool {
    match entry {
        LogEntry::Gap(_) => true,
        LogEntry::Line(line) => search.is_none_or(|text| line.text.contains(text)),
    }
}

/// The entry of an answer: the entry of the seed with its position.
fn item(entry: &LogEntry, position: u64) -> LogItem {
    LogItem {
        position: LogPosition::new(position),
        entry: entry.clone(),
    }
}

/// What a read gives: the entries of the answer, its `next` and its `more`.
struct Part {
    entries: Vec<LogItem>,
    next: u64,
    more: bool,
}

/// The end of the log: the entries are offered from the last one backwards, until the budget
/// refuses one or none is left. Never cut, and `next` is the end.
fn tail(
    entries: &[LogEntry],
    positions: &[u64],
    end: u64,
    search: Option<&str>,
    mut budget: LogBudget,
) -> Part {
    let mut taken = Vec::new();
    for (entry, position) in entries.iter().zip(positions).rev() {
        if !offered(entry, search) {
            continue;
        }
        if !budget.take(entry) {
            break;
        }
        taken.push(item(entry, *position));
    }
    taken.reverse();
    Part {
        entries: taken,
        next: end,
        more: false,
    }
}

/// The entries from the index `start` on, within a window of examined entries.
fn forward(
    entries: &[LogEntry],
    positions: &[u64],
    end: u64,
    start: usize,
    search: Option<&str>,
    mut budget: LogBudget,
) -> Part {
    // The window: the entries that one answer may examine. The limit is at most the largest
    // limit of the contract, so the sum does not overflow.
    let window = budget
        .limit()
        .saturating_add(1)
        .saturating_add(RUN_LOG_SLACK);
    let window = usize::try_from(window).unwrap_or(usize::MAX);
    let mut taken = Vec::new();
    let rest = entries.iter().zip(positions).skip(start);
    for (examined, (entry, position)) in rest.enumerate() {
        if examined == window {
            // Cut: the window is used up, nothing was refused, and this entry is left.
            return Part {
                entries: taken,
                next: *position,
                more: true,
            };
        }
        if !offered(entry, search) {
            continue;
        }
        if !budget.take(entry) {
            // Refused: the answer ends before this entry.
            return Part {
                entries: taken,
                next: *position,
                more: true,
            };
        }
        taken.push(item(entry, *position));
    }
    // End: no entry was left.
    Part {
        entries: taken,
        next: end,
        more: false,
    }
}

/// The answer `not_found` with this message.
fn not_found(message: String) -> ApiError {
    ApiError::new(ErrorCode::NotFound, message)
}

impl Handle<RunLogRequest> for Stub {
    async fn handle(
        &self,
        caller: &Caller,
        request: RunLogRequest,
    ) -> Result<RunLogResponse, ApiError> {
        self.admit(caller, &request).await?;
        let run = RunRef {
            space: request.space.clone(),
            workflow: request.workflow.clone(),
            run_id: request.run_id.clone(),
        };
        let step = &request.step;
        let run_id = &run.run_id;
        let state = self.state();

        // The run, the step, the attempt and the log, in this order; the position comes last.
        let Some(RunSlot::Run(seeded)) = state.seed.runs.get(&run_key(&run)) else {
            return Err(not_found(format!(
                "the workflow {} of the space {} has no run {run_id}",
                run.workflow, run.space
            )));
        };
        let Some(step_seed) = seeded.step_seed(step) else {
            return Err(not_found(format!(
                "the step {step} of the run {run_id} has no state"
            )));
        };
        let attempts = step_seed.attempts();
        let chosen = match request.attempt {
            Some(number) => attempts
                .iter()
                .rev()
                .find(|seeded| seeded.attempt().number == number)
                .ok_or_else(|| {
                    not_found(format!(
                        "the step {step} of the run {run_id} has no attempt {number}"
                    ))
                })?,
            None => attempts.last().ok_or_else(|| {
                not_found(format!(
                    "the step {step} of the run {run_id} has no attempt"
                ))
            })?,
        };
        let number = chosen.attempt().number;
        let ended = chosen.attempt().ended_at.is_some();
        let entries: &[LogEntry] = match chosen.log() {
            Some(entries) => entries,
            None if ended => {
                return Err(not_found(format!(
                    "the attempt {number} of the step {step} of the run {run_id} has ended and has no log"
                )));
            }
            // Nothing is written yet: the log with no entry.
            None => &[],
        };

        let positions = positions(entries);
        let end = positions.last().copied().unwrap_or(0);
        // An empty search text is no search: the server refuses it before it comes here.
        let search = request.search.as_deref().filter(|text| !text.is_empty());
        let budget = LogBudget::of(&request);
        let part = match request.after {
            None => tail(entries, &positions, end, search, budget),
            Some(after) => {
                let Some(start) = start_of(entries, &positions, after.get()) else {
                    return Err(ApiError::new(
                        ErrorCode::Invalid,
                        format!(
                            "{after} is not a position of the log of the attempt {number} of the step {step} of the run {run_id}"
                        ),
                    ));
                };
                forward(entries, &positions, end, start, search, budget)
            }
        };
        Ok(RunLogResponse {
            attempt: number,
            entries: part.entries,
            next: LogPosition::new(part.next),
            more: part.more,
            ended,
        })
    }
}
