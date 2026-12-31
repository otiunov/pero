//! The step logs of the file store: one read of the log of one attempt.
//!
//! A call has two parts. On the calling thread the step state is read and the attempt is
//! chosen. Everything of the log file follows in one piece of work that is handed to
//! `blocking::off_thread`: the look at the log path, the one open, the header, the note, and
//! the scan, which reads the file in pieces of 65 536 bytes, from its end backwards for the
//! last entries and from a position forwards otherwise.
//!
//! This module only reads: it creates, writes, renames and removes nothing. Nothing is kept
//! between two calls. No error and no report holds a byte of a log file or the search text.

#[cfg(test)]
mod tests;

use std::num::NonZeroU32;

use pero_contracts::api::{LogBudget, LogItem, RunLogRequest, RunLogResponse, RunRef};
use pero_contracts::step_log::{
    LINE_PREFIX_LEN, LogEntry, LogGap, LogHeader, LogHeaderError, LogMap, LogPosition, MAX_GAP_LEN,
    MAX_HEADER_LEN, MAX_LINE_LEN, MAX_TEXT_LEN,
};

use crate::error::ReadLogError;
use crate::log_store::{DamagedLines, LOG_SCAN_LIMIT, LogRead, LogStore};

use super::FileStore;
use super::blocking;
use super::io::{Io, Kind, Opened};

/// The most bytes that one read of the scan asks for.
const PIECE: u64 = 65_536;

/// The byte that ends every line of a log file, and that no entry holds.
const LINE_FEED: u8 = b'\n';

/// A length in memory as a number of bytes of a file. Every length here is at most one
/// piece, so the conversion never saturates.
fn wide(len: usize) -> u64 {
    u64::try_from(len).unwrap_or(u64::MAX)
}

/// A number of bytes of a file, at most `most`, as a length in memory.
fn narrow(len: u64, most: usize) -> usize {
    usize::try_from(len).map_or(most, |len| len.min(most))
}

/// What a call looks for in the text of a line.
#[derive(Debug)]
pub(super) enum Search {
    /// Nothing: every line is an entry of the answer.
    None,
    /// The lines whose text holds these bytes as one run.
    Text(String),
    /// A text of more bytes than the text of an entry has: it is in no line, and nothing of
    /// it is kept.
    InNoLine,
}

impl Search {
    /// The search of a request. An empty text is no search, and a text that no line can
    /// hold is not copied.
    fn of(text: Option<&str>) -> Search {
        match text {
            None | Some("") => Search::None,
            Some(text) if text.len() > MAX_TEXT_LEN => Search::InNoLine,
            Some(text) => Search::Text(text.to_owned()),
        }
    }

    /// Whether a line of at most `MAX_LINE_LEN` bytes is passed over: the search has a text,
    /// and the bytes of the line after its prefix do not hold it.
    fn passes_over(&self, line: &[u8]) -> bool {
        match self {
            Search::None => false,
            Search::InNoLine => true,
            Search::Text(text) => !holds(line.get(LINE_PREFIX_LEN..).unwrap_or(&[]), text),
        }
    }
}

/// Whether `bytes` hold the bytes of `text` as one run.
///
/// `text` is UTF-8 and not empty, so inside bytes that need not be UTF-8 it can only lie
/// within one run of valid UTF-8. Each run is searched with the search of the standard
/// library for a `str`, whose cost grows with the bytes of the run plus the bytes of the
/// text and not with their product.
fn holds(bytes: &[u8], text: &str) -> bool {
    bytes.utf8_chunks().any(|chunk| {
        let run = chunk.valid();
        run.len() >= text.len() && run.contains(text)
    })
}

/// What the work on the log file is told of the request and of the chosen attempt. It owns
/// what it holds, and it holds nothing of the store.
#[derive(Debug)]
pub(super) struct Ask {
    /// The number of the chosen attempt.
    pub(super) attempt: u32,
    /// Whether the chosen attempt has an end time in the step state.
    pub(super) ended: bool,
    /// `after` of the request.
    pub(super) after: Option<LogPosition>,
    /// `search` of the request.
    pub(super) search: Search,
    /// `limit` of the request.
    pub(super) limit: Option<NonZeroU32>,
    /// `max_bytes` of the request.
    pub(super) max_bytes: Option<NonZeroU32>,
}

impl Ask {
    /// The answer for a log with the one position 0: no entries, when the request asks for
    /// the last entries or for the entries from 0 on.
    fn empty_log(&self, path: &str) -> Result<LogRead, ReadLogError> {
        match self.after {
            Some(after) if after != LogPosition::START => Err(ReadLogError::NotAPosition {
                path: path.to_owned(),
                after,
            }),
            _ => Ok(self.read(
                Vec::new(),
                LogPosition::START,
                false,
                false,
                DamagedLines::default(),
            )),
        }
    }

    /// A log is missing: the empty log while the attempt runs, an error after it has ended.
    fn missing_log(&self, path: &str) -> Result<LogRead, ReadLogError> {
        if self.ended {
            return Err(ReadLogError::NoLog {
                path: path.to_owned(),
            });
        }
        self.empty_log(path)
    }

    /// What the call returns.
    fn read(
        &self,
        entries: Vec<LogItem>,
        next: LogPosition,
        more: bool,
        cut: bool,
        damaged: DamagedLines,
    ) -> LogRead {
        LogRead {
            answer: RunLogResponse {
                attempt: self.attempt,
                entries,
                next,
                more,
                ended: self.ended,
            },
            cut,
            damaged,
        }
    }
}

/// The opened log file: the first `size` bytes behind the one handle of the call.
struct Log<'a> {
    io: &'a Io,
    /// The log path, for the errors alone once the file is open.
    path: &'a str,
    opened: Opened,
}

impl Log<'_> {
    /// `S`: the size of the file when it was opened.
    fn size(&self) -> u64 {
        self.opened.size
    }

    /// One read through the handle: fills `buffer` from `offset` on.
    fn read_at(&self, offset: u64, buffer: &mut [u8]) -> Result<(), ReadLogError> {
        self.io.read_at(self.path, &self.opened, offset, buffer)?;
        Ok(())
    }

    fn no_line_end(&self) -> ReadLogError {
        ReadLogError::NoLineEnd {
            path: self.path.to_owned(),
        }
    }

    /// The note that the header names at the position `at`, with its offset `N`, when it is
    /// at its place: `N` is inside the file, the byte before it is a line feed, and the line
    /// that starts there ends within the length of a note and is one.
    fn note(&self, header_len: u64, at: LogPosition) -> Result<Note, ReadLogError> {
        let no_note = || ReadLogError::NoNote {
            path: self.path.to_owned(),
            at,
        };
        let size = self.size();
        let Some(offset) = header_len.checked_add(at.get()).filter(|n| *n < size) else {
            return Err(no_note());
        };
        // The header has at least its line feed, so `offset` is at least 1.
        let Some(from) = offset.checked_sub(1) else {
            return Err(no_note());
        };
        let mut buffer = [0_u8; MAX_GAP_LEN + 1];
        let most = buffer.len();
        let Some(bytes) = buffer.get_mut(..narrow(size.saturating_sub(from), most)) else {
            return Err(no_note());
        };
        self.read_at(from, bytes)?;
        let Some((before, rest)) = bytes.split_first() else {
            return Err(no_note());
        };
        if *before != LINE_FEED {
            return Err(no_note());
        }
        let line = rest
            .iter()
            .position(|byte| *byte == LINE_FEED)
            .and_then(|end| rest.get(..end));
        match line.map(LogEntry::decode) {
            Some(Ok(LogEntry::Gap(gap))) => Ok(Note { offset, gap }),
            _ => Err(no_note()),
        }
    }
}

/// The note of a file, read at the place that the header names.
#[derive(Debug)]
struct Note {
    /// `N`: the offset at which the line of the note starts.
    offset: u64,
    /// The note.
    gap: LogGap,
}

/// The part of a line that lies in the pieces read before the one in which the line is
/// completed. Its bytes are kept only while the line can still be an entry.
#[derive(Debug, Default)]
struct Partial {
    /// How many bytes of the line were seen.
    len: u64,
    /// Those bytes, while there are at most `MAX_LINE_LEN` of them; empty after that.
    bytes: Vec<u8>,
}

impl Partial {
    /// Counts `part` to the line and says whether its bytes are still kept.
    fn grows(&mut self, part: &[u8]) -> bool {
        self.len = self.len.saturating_add(wide(part.len()));
        if self.len > wide(MAX_LINE_LEN) {
            // Nothing of a line that is too long is kept.
            self.bytes = Vec::new();
            return false;
        }
        true
    }

    /// `part` follows what was seen of the line.
    fn append(&mut self, part: &[u8]) {
        if self.grows(part) {
            self.bytes.extend_from_slice(part);
        }
    }

    /// `part` comes before what was seen of the line.
    fn prepend(&mut self, part: &[u8]) {
        if self.grows(part) {
            self.bytes.splice(0..0, part.iter().copied());
        }
    }
}

/// The examining of the lines of one call: the budget, the entries it took and the count of
/// the damaged lines.
struct Examining<'a> {
    map: LogMap,
    note: Option<Note>,
    search: &'a Search,
    budget: LogBudget,
    /// The entries that the budget took, in the order in which they were offered.
    entries: Vec<LogItem>,
    damaged: DamagedLines,
}

impl Examining<'_> {
    /// Examines the line that starts at `offset` and is `first` followed by `second`: the
    /// two parts are joined only when both hold bytes. `len` is the length of the whole
    /// line; when it is more than `MAX_LINE_LEN`, the parts need not hold the line.
    ///
    /// `true` when the budget refused the entry of the line, which ends the examining.
    fn line(&mut self, offset: u64, len: u64, first: &[u8], second: &[u8]) -> bool {
        if len > wide(MAX_LINE_LEN) {
            self.examine(offset, None)
        } else if second.is_empty() {
            self.examine(offset, Some(first))
        } else if first.is_empty() {
            self.examine(offset, Some(second))
        } else {
            self.examine(offset, Some(&[first, second].concat()))
        }
    }

    /// Examines one line, in the order of the specification (section 6, step 8). `line` is
    /// `None` for a line of more than `MAX_LINE_LEN` bytes.
    ///
    /// `true` when the budget refused the entry of the line.
    fn examine(&mut self, offset: u64, line: Option<&[u8]>) -> bool {
        // 1. The note, by its offset.
        if let Some(note) = &self.note
            && note.offset == offset
        {
            let entry = LogEntry::Gap(note.gap);
            return self.offer(offset, entry);
        }
        // 2. A line that is longer than an entry.
        let Some(line) = line else {
            self.damaged(offset);
            return false;
        };
        // 3. With a search, a line that does not hold the text is not decoded.
        if self.search.passes_over(line) {
            return false;
        }
        // 4. The entry of the line.
        match LogEntry::decode(line) {
            Ok(entry @ LogEntry::Line(_)) => self.offer(offset, entry),
            Ok(LogEntry::Gap(_)) | Err(_) => {
                self.damaged(offset);
                false
            }
        }
    }

    /// Offers an entry to the budget. `true` when the budget refused it.
    fn offer(&mut self, offset: u64, entry: LogEntry) -> bool {
        if !self.budget.take(&entry) {
            return true;
        }
        self.entries.push(LogItem {
            position: self.map.position_of(offset),
            entry,
        });
        false
    }

    /// Counts one damaged line.
    fn damaged(&mut self, offset: u64) {
        let position = self.map.position_of(offset);
        self.damaged.count = self.damaged.count.saturating_add(1);
        if self.damaged.first.is_none_or(|first| position < first) {
            self.damaged.first = Some(position);
        }
    }
}

/// Where a scan ended.
struct Ended {
    /// `answer.next`.
    next: LogPosition,
    /// `answer.more`.
    more: bool,
    /// `LogRead::cut`.
    cut: bool,
}

/// The buffer of the pieces of a scan of `scan` bytes: one piece, or the whole scan when it
/// is shorter.
fn piece_buffer(scan: u64) -> Vec<u8> {
    vec![0_u8; narrow(scan, narrow(PIECE, usize::MAX))]
}

/// The tail: the lines within the last `scan_limit` bytes of the file, from the last one to
/// the first one, until the budget refuses an entry or no line is left.
fn tail(
    log: &Log,
    header_len: u64,
    scan_limit: u64,
    examining: &mut Examining,
) -> Result<Ended, ReadLogError> {
    let size = log.size();
    // `W0`: where the scan starts.
    let scan_start = header_len.max(size.saturating_sub(scan_limit));
    let mut buffer = piece_buffer(size.saturating_sub(scan_start));
    // `E`, once a line feed was found: the offset after the last line feed of the scan.
    let mut end_of_log: Option<u64> = None;
    // The line whose line feed was found and whose start was not: what the pieces read so
    // far hold of it. Before the first line feed there is none, and the bytes are those of
    // the fragment.
    let mut open: Option<Partial> = None;
    let mut refused = false;
    // The pieces, from the end of the file backwards: `piece_end` is where the next one ends.
    let mut piece_end = size;
    'pieces: while piece_end > scan_start {
        let piece_start = scan_start.max(piece_end.saturating_sub(PIECE));
        let wanted = narrow(piece_end.saturating_sub(piece_start), buffer.len());
        let Some(piece) = buffer.get_mut(..wanted) else {
            break;
        };
        log.read_at(piece_start, piece)?;
        // The bytes of the piece before `upto` are not yet given to a line.
        let mut upto = piece.len();
        loop {
            let part = piece.get(..upto).unwrap_or(&[]);
            let Some(feed) = part.iter().rposition(|byte| *byte == LINE_FEED) else {
                if let Some(line) = &mut open {
                    line.prepend(part);
                }
                break;
            };
            // The line that starts after this line feed.
            let line_start = piece_start.saturating_add(wide(feed)).saturating_add(1);
            match open.take() {
                Some(rest) => {
                    let first = part.get(feed.saturating_add(1)..).unwrap_or(&[]);
                    let len = rest.len.saturating_add(wide(first.len()));
                    if examining.line(line_start, len, first, &rest.bytes) {
                        refused = true;
                        break 'pieces;
                    }
                }
                None => end_of_log = Some(line_start),
            }
            open = Some(Partial::default());
            upto = feed;
        }
        piece_end = piece_start;
    }
    let Some(end_of_log) = end_of_log else {
        // The scan holds no line feed.
        if scan_start > header_len {
            return Err(log.no_line_end());
        }
        return Ok(Ended {
            next: examining.map.position_of(header_len),
            more: false,
            cut: false,
        });
    };
    if !refused && scan_start == header_len {
        // The first line of the log starts at the end of the header and after no line feed.
        if let Some(first) = open.take() {
            refused = examining.line(header_len, first.len, &first.bytes, &[]);
        }
    }
    // A line that starts before the scan, or at its first byte, is not within the scan:
    // what `open` holds of it is dropped.
    examining.entries.reverse();
    Ok(Ended {
        next: examining.map.position_of(end_of_log),
        more: false,
        cut: !refused && scan_start > header_len,
    })
}

/// From a position on: the lines that start at `start` or later and whose line feed is
/// within `scan_limit` bytes from there, from the first one to the last one, until the
/// budget refuses an entry or no line is left.
fn forward(
    log: &Log,
    start: u64,
    scan_limit: u64,
    examining: &mut Examining,
) -> Result<Ended, ReadLogError> {
    let size = log.size();
    // `W`: where the scan ends.
    let scan_end = size.min(start.saturating_add(scan_limit));
    let mut buffer = piece_buffer(scan_end.saturating_sub(start));
    // The line that is being read: where it starts, and what the pieces before hold of it.
    let mut line_start = start;
    let mut begun = Partial::default();
    let mut piece_start = start;
    while piece_start < scan_end {
        let piece_end = scan_end.min(piece_start.saturating_add(PIECE));
        let wanted = narrow(piece_end.saturating_sub(piece_start), buffer.len());
        let Some(piece) = buffer.get_mut(..wanted) else {
            break;
        };
        log.read_at(piece_start, piece)?;
        // The bytes of the piece from `from` on are not yet given to a line.
        let mut from = 0_usize;
        loop {
            let part = piece.get(from..).unwrap_or(&[]);
            let Some(feed) = part.iter().position(|byte| *byte == LINE_FEED) else {
                begun.append(part);
                break;
            };
            let second = part.get(..feed).unwrap_or(&[]);
            let len = begun.len.saturating_add(wide(second.len()));
            if examining.line(line_start, len, &begun.bytes, second) {
                return Ok(Ended {
                    next: examining.map.position_of(line_start),
                    more: true,
                    cut: false,
                });
            }
            begun = Partial::default();
            from = from.saturating_add(feed).saturating_add(1);
            line_start = piece_start.saturating_add(wide(from));
        }
        piece_start = piece_end;
    }
    // No line was left. `line_start` is the offset after the last line within the scan.
    if scan_end == size {
        // What follows the last line feed is the fragment: the end of the log.
        Ok(Ended {
            next: examining.map.position_of(line_start),
            more: false,
            cut: false,
        })
    } else if line_start > start {
        Ok(Ended {
            next: examining.map.position_of(line_start),
            more: true,
            cut: true,
        })
    } else {
        Err(log.no_line_end())
    }
}

/// Everything that one call does with the log file at `path`: operations 2 and later of the
/// specification (section 6). `scan_limit` is the most bytes of the file in which it looks
/// for line feeds; the store passes `LOG_SCAN_LIMIT`.
pub(super) fn read(
    io: &Io,
    path: &str,
    ask: &Ask,
    scan_limit: u64,
) -> Result<LogRead, ReadLogError> {
    let not_a_file = || ReadLogError::NotAFile {
        path: path.to_owned(),
    };
    // The look, which follows no link, and the open, only of a regular file.
    match io.inspect(path)? {
        None => return ask.missing_log(path),
        Some(Kind::File) => {}
        Some(Kind::Folder | Kind::Other) => return Err(not_a_file()),
    }
    let Some(opened) = io.open(path)? else {
        return ask.missing_log(path);
    };
    if opened.kind != Kind::File {
        return Err(not_a_file());
    }
    let log = Log { io, path, opened };
    let size = log.size();

    // The header.
    if size == 0 {
        return ask.empty_log(path);
    }
    let mut buffer = [0_u8; MAX_HEADER_LEN];
    let most = buffer.len();
    let Some(start_of_file) = buffer.get_mut(..narrow(size, most)) else {
        return ask.empty_log(path);
    };
    log.read_at(0, start_of_file)?;
    if start_of_file.len() < MAX_HEADER_LEN && !start_of_file.contains(&LINE_FEED) {
        // A log whose header is not written yet.
        return ask.empty_log(path);
    }
    let (header, header_len) = match LogHeader::decode(start_of_file) {
        Ok((header, len)) => (header, wide(len)),
        // The bytes that this error shows are bytes of the file: they are dropped.
        Err(LogHeaderError::Malformed { .. }) => {
            return Err(ReadLogError::NotALog {
                path: path.to_owned(),
            });
        }
        Err(LogHeaderError::Unsupported { source }) => {
            return Err(ReadLogError::Unsupported {
                path: path.to_owned(),
                source,
            });
        }
    };

    // The note.
    let (map, note) = match header.gap_at {
        None => (
            LogMap::without_gap(narrow(header_len, MAX_HEADER_LEN)),
            None,
        ),
        Some(at) => {
            let note = log.note(header_len, at)?;
            let map = LogMap::with_gap(narrow(header_len, MAX_HEADER_LEN), at, &note.gap);
            (map, Some(note))
        }
    };

    let mut examining = Examining {
        map,
        note,
        search: &ask.search,
        budget: LogBudget::new(ask.limit, ask.max_bytes),
        entries: Vec::new(),
        damaged: DamagedLines::default(),
    };
    let ended = match ask.after {
        None => tail(&log, header_len, scan_limit, &mut examining)?,
        Some(after) => {
            let not_a_position = || ReadLogError::NotAPosition {
                path: path.to_owned(),
                after,
            };
            let start = map.offset_of(after);
            if start > size {
                return Err(not_a_position());
            }
            if start != header_len {
                // A position of the log is the start of a line: a line feed is before it.
                let Some(before) = start.checked_sub(1) else {
                    return Err(not_a_position());
                };
                let mut byte = [0_u8; 1];
                log.read_at(before, &mut byte)?;
                if byte != [LINE_FEED] {
                    return Err(not_a_position());
                }
            }
            forward(&log, start, scan_limit, &mut examining)?
        }
    };
    Ok(ask.read(
        examining.entries,
        ended.next,
        ended.more,
        ended.cut,
        examining.damaged,
    ))
}

impl LogStore for FileStore {
    async fn read_log(&self, request: &RunLogRequest) -> Result<LogRead, ReadLogError> {
        let run = RunRef {
            space: request.space.clone(),
            workflow: request.workflow.clone(),
            run_id: request.run_id.clone(),
        };
        // The step state first, on this thread: `ended` is what it says before any byte of
        // the log is read.
        let Some(state) = self.read_step(&run, &request.step)? else {
            return Err(ReadLogError::NoStepState {
                path: self.layout.step_state(&run, &request.step),
            });
        };
        let chosen = match request.attempt {
            Some(number) => state
                .attempts
                .iter()
                .rev()
                .find(|attempt| attempt.number == number),
            None => state.attempts.last(),
        };
        let Some(chosen) = chosen else {
            return Err(ReadLogError::NoAttempt {
                run,
                step: request.step.clone(),
                attempt: request.attempt,
            });
        };
        let path = self.layout.log_file(&run, &request.step, chosen.number);
        let ask = Ask {
            attempt: chosen.number,
            ended: chosen.ended_at.is_some(),
            after: request.after,
            search: Search::of(request.search.as_deref()),
            limit: request.limit,
            max_bytes: request.max_bytes,
        };
        // Everything of the log, in one piece of work that owns what it uses.
        blocking::off_thread(&self.io, move |io| read(io, &path, &ask, LOG_SCAN_LIMIT))
            .await
            .map_err(|source| ReadLogError::Worker { source })?
    }
}
