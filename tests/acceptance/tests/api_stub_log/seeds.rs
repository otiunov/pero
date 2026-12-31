//! The section “Seeds” of `test-cases.md`: the users, the addresses, the attempt `A` with the
//! run that holds it, the entries, the logs with their positions, and the seeds with several
//! steps and several runs.
//!
//! Every seed is built through the functions of the seed and of the builders, never as a
//! literal of a state document or of an entry: an entry of this file is a call of `line`, of
//! `continued` or of `gap` of `AttemptSeed`, and what an answer holds of it is its JSON text
//! `J`, written from the table of the test cases and never read from the stub. The positions
//! of a log are the numbers of that table. Where a log is one entry many times, or is built
//! from `RUN_LOG_SLACK`, they follow from the bytes of its entries, as the test cases say.
//!
//! No log that a stub gets is of the list that ends LS5 of the specification: an entry with
//! `continued` follows an entry of its stream or stands in a log with a note, and a note has
//! at least 30 `bytes` for each of its `lines`. The logs also keep what a wrapper with a
//! steady clock keeps: the times of the lines do not go back, and no entry is earlier than
//! the start of its attempt. `bad` is the one entry that a stub must refuse.

use pero_api::stub::{AttemptSeed, RunSeed, Seed, StepSeed};
use pero_contracts::api::{AccessLevel, ManagedBy, RunRef};
use pero_contracts::state::{FailureReason, NotRunReason, RunRequestKind, RunStatus, StepStatus};
use pero_contracts::step_log::LogStream;
use pero_contracts::{Interval, Timestamp};
use serde_json::Value;

use crate::support::{
    ALICE, BOB, CAROL, DAVE, ERIN, Expected, Item, addr, at, count, day_time, got, iv, json, key,
    paused, record, slack, space, step, ts,
};
use crate::values::{
    AW_L, AW_S, J_E1, J_E2, J_E3, J_E4, J_E5, J_E6, J_E7, J_G3, J_G4, J_GX, J_H1, J_H2, J_X1, J_X2,
    J_X6, J_X7, J_X8, J_X9, PP, YL,
};

// ---------------------------------------------------------------------------------------
// The users, the addresses and the intervals
// ---------------------------------------------------------------------------------------

/// `USERS` of the test cases: five users, the spaces `team` (folder) and `sandbox` (API), and
/// the levels of the table: `alice` member and `bob` reader of `team`, `erin` reader of
/// `sandbox`, `carol` administrator, `dave` nothing.
pub fn users() -> Seed {
    let (team, sandbox) = (space("team"), space("sandbox"));
    Seed::new()
        .user(ALICE, "alice")
        .user(BOB, "bob")
        .user(CAROL, "carol")
        .user(DAVE, "dave")
        .user(ERIN, "erin")
        .administrator("carol")
        .space(&team, ManagedBy::Folder)
        .space(&sandbox, ManagedBy::Api)
        .grant(&team, "alice", AccessLevel::Member)
        .grant(&team, "bob", AccessLevel::Reader)
        .grant(&sandbox, "erin", AccessLevel::Reader)
}

/// `RO` of the test cases: the run of `one`.
pub fn ro() -> RunRef {
    addr("team", "portal-export", "2026-12-10T03-00-00Z_k7f2")
}

/// `RR` of the test cases: a rerun, in `STEPS`.
pub fn rr() -> RunRef {
    addr("team", "portal-export", "2026-12-10T04-00-00Z_r2r2")
}

/// `RF` of the test cases: a failed run, in `STEPS`.
pub fn rf() -> RunRef {
    addr("team", "portal-export", "2026-12-09T03-00-00Z_f41d")
}

/// `RS` of the test cases: a run of `sandbox` with the run id of `RO`.
pub fn rs() -> RunRef {
    addr("sandbox", "portal-export", "2026-12-10T03-00-00Z_k7f2")
}

/// `RZ` of the test cases: a run of case 5.
pub fn rz() -> RunRef {
    addr("team", "portal-export", "2026-12-11T00-00-00Z_zzzz")
}

/// `DEAD` of the test cases: an address that is seeded as unusable.
pub fn dead() -> RunRef {
    addr("team", "portal-export", "2026-12-08T03-00-00Z_dead")
}

/// `NONE` of the test cases: an address that no seed has.
pub fn none() -> RunRef {
    addr("team", "portal-export", "2026-12-07T03-00-00Z_none")
}

/// `SIX(k)` of the test cases, for `k` of 0 to 5.
pub fn six_run(k: usize) -> RunRef {
    assert!(k < 6, "SIX has the runs 0 to 5");
    addr(
        "team",
        "portal-export",
        &format!("2026-12-10T03-00-00Z_six{k}"),
    )
}

/// `DAY` of the test cases.
pub fn day() -> Interval {
    iv("2026-12-09T03:00:00.000Z", "2026-12-10T03:00:00.000Z")
}

/// `PREV` of the test cases.
pub fn prev() -> Interval {
    iv("2026-12-08T03:00:00.000Z", "2026-12-09T03:00:00.000Z")
}

// ---------------------------------------------------------------------------------------
// The attempt, and the run that holds it
// ---------------------------------------------------------------------------------------

/// `A` of the test cases.
pub fn a() -> AttemptSeed {
    AttemptSeed::new(1, at("03:00:02.000"))
}

/// `done(a)` of the test cases.
pub fn done(attempt: AttemptSeed) -> AttemptSeed {
    attempt.ended_at(at("03:00:07.000")).exit_code(0)
}

/// The run at `RO` without a step state.
pub fn run_start() -> RunSeed {
    RunSeed::new(&ro(), 7, YL, RunStatus::Running, day()).manual("alice")
}

/// `run_of(a)` of the test cases.
pub fn run_of(attempt: AttemptSeed) -> RunSeed {
    run_start().step(StepSeed::new(step("fetch"), StepStatus::Running).attempt(attempt))
}

/// `run_done(a)` of the test cases.
pub fn run_done(attempt: AttemptSeed) -> RunSeed {
    run_start().step(StepSeed::new(step("fetch"), StepStatus::Success).attempt(done(attempt)))
}

/// `one(a)` of the test cases.
pub fn one(attempt: AttemptSeed) -> Seed {
    users().run(run_of(attempt))
}

/// `one_done(a)` of the test cases.
pub fn one_done(attempt: AttemptSeed) -> Seed {
    users().run(run_done(attempt))
}

// ---------------------------------------------------------------------------------------
// The entries
// ---------------------------------------------------------------------------------------

/// `O` of the test cases.
pub const O: LogStream = LogStream::Out;
/// `E` of the test cases.
pub const E: LogStream = LogStream::Err;

/// What an entry is: the call that adds it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Call {
    /// `line(at, stream, text)`, or `continued(at, stream, text)`.
    Line {
        stream: LogStream,
        continued: bool,
        text: String,
    },
    /// `gap(at, bytes, lines)`.
    Gap { bytes: u64, lines: u64 },
}

/// An entry of the table of the test cases: the call that adds it to the log of an attempt,
/// its JSON text in an answer, and its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The name of the entry in the test cases.
    pub name: &'static str,
    /// The time of the entry, as its text.
    time: String,
    call: Call,
    /// `J(x)`, where the test cases write it out.
    written: Option<&'static str>,
    /// The bytes of the entry by the table: those of `log_entry_bytes`.
    pub bytes: u64,
}

/// A time of the table: `hh:mm:ss.mmm` of 2026-12-10, or a whole timestamp where a date is
/// written.
fn time_of(time: &str) -> String {
    if time.contains('T') {
        time.to_owned()
    } else {
        day_time(time)
    }
}

/// The entry that `line(at, stream, text)` adds.
fn line(name: &'static str, time: &str, stream: LogStream, text: &str, bytes: u64) -> Entry {
    Entry {
        name,
        time: time_of(time),
        call: Call::Line {
            stream,
            continued: false,
            text: text.to_owned(),
        },
        written: None,
        bytes,
    }
}

/// The entry that `continued(at, stream, text)` adds.
fn part(name: &'static str, time: &str, stream: LogStream, text: &str, bytes: u64) -> Entry {
    Entry {
        name,
        time: time_of(time),
        call: Call::Line {
            stream,
            continued: true,
            text: text.to_owned(),
        },
        written: None,
        bytes,
    }
}

/// The entry that `gap(at, bytes, lines)` adds; `entry_bytes` are the bytes of the note itself.
fn note(name: &'static str, time: &str, bytes: u64, lines: u64, entry_bytes: u64) -> Entry {
    Entry {
        name,
        time: time_of(time),
        call: Call::Gap { bytes, lines },
        written: None,
        bytes: entry_bytes,
    }
}

impl Entry {
    /// With `J(x)` as the test cases write it out.
    fn written(mut self, text: &'static str) -> Entry {
        self.written = Some(text);
        self
    }

    /// The time of the entry.
    pub fn at(&self) -> Timestamp {
        ts(&self.time)
    }

    /// `.x` on an attempt: the call that adds this entry to its log.
    pub fn on(&self, attempt: AttemptSeed) -> AttemptSeed {
        match &self.call {
            Call::Line {
                stream,
                continued: false,
                text,
            } => attempt.line(self.at(), *stream, text.as_str()),
            Call::Line {
                stream,
                continued: true,
                text,
            } => attempt.continued(self.at(), *stream, text.as_str()),
            Call::Gap { bytes, lines } => attempt.gap(self.at(), *bytes, *lines),
        }
    }

    /// `J(x)` of the test cases: the JSON of the entry in an answer. For a line it is
    /// `{"kind":"line","at":"<at>","stream":"<out or err>","continued":<true or false>,
    /// "text":<the text as JSON>}`, and for a note
    /// `{"kind":"gap","at":"<at>","bytes":<bytes>,"lines":<lines>}`. Where the test cases
    /// write the text out, it is that text, which must agree with the table.
    #[track_caller]
    pub fn j(&self) -> Value {
        let by_the_table = json(&match &self.call {
            Call::Line {
                stream,
                continued,
                text,
            } => format!(
                r#"{{"kind":"line","at":"{}","stream":"{stream}","continued":{continued},"text":{}}}"#,
                self.time,
                Value::from(text.as_str())
            ),
            Call::Gap { bytes, lines } => format!(
                r#"{{"kind":"gap","at":"{}","bytes":{bytes},"lines":{lines}}}"#,
                self.time
            ),
        });
        match self.written {
            Some(text) => {
                let written = json(text);
                assert!(
                    written == by_the_table,
                    "J({}) as it is written out is not the entry of the table:\n  written   {written}\n  the table {by_the_table}",
                    self.name
                );
                written
            }
            None => by_the_table,
        }
    }

    /// Whether the entry is the note.
    pub fn is_note(&self) -> bool {
        matches!(self.call, Call::Gap { .. })
    }
}

pub fn e1() -> Entry {
    line("e1", "03:00:02.500", O, "fetching page 1", 45).written(J_E1)
}

pub fn e2() -> Entry {
    line("e2", "03:00:02.731", E, "warning: slow response", 52).written(J_E2)
}

pub fn e3() -> Entry {
    line("e3", "03:00:03.004", O, "done", 34).written(J_E3)
}

pub fn e4() -> Entry {
    line("e4", "03:00:04.000", O, "fetching page 2", 45).written(J_E4)
}

pub fn e5() -> Entry {
    part("e5", "03:00:04.250", O, " (retry)", 38).written(J_E5)
}

pub fn e6() -> Entry {
    line("e6", "03:00:05.000", E, "", 30).written(J_E6)
}

pub fn e7() -> Entry {
    line("e7", "03:00:06.000", O, "bye", 33).written(J_E7)
}

pub fn g3() -> Entry {
    note("g3", "03:00:05.100", 86, 2, 46).written(J_G3)
}

pub fn g4() -> Entry {
    note("g4", "03:00:06.100", 131, 3, 47).written(J_G4)
}

/// An escape sequence, a bell, a tab and a carriage return at the end.
pub fn x1() -> Entry {
    line(
        "x1",
        "03:00:02.100",
        O,
        "\u{1b}[31mFAILED\u{1b}[0m\u{7} 3 rows\tskipped\r",
        62,
    )
    .written(J_X1)
}

/// Two spaces at each end, characters of two and of three bytes, and the micro sign U+00B5.
pub fn x2() -> Entry {
    line(
        "x2",
        "03:00:02.200",
        E,
        "  gr\u{f6}\u{df}e: 5 \u{b5}s \u{2713}  ",
        52,
    )
    .written(J_X2)
}

pub fn x3() -> Entry {
    line("x3", "03:00:02.300", O, "Error: disk", 41)
}

pub fn x4() -> Entry {
    line("x4", "03:00:02.400", O, "error: disk", 41)
}

pub fn x5() -> Entry {
    line("x5", "03:00:02.500", O, "", 30)
}

/// A text that looks like the prefix of a line.
pub fn x6() -> Entry {
    line(
        "x6",
        "03:00:02.600",
        E,
        "2026-12-10T03:00:09.000Z out fake",
        63,
    )
    .written(J_X6)
}

/// A text that looks like a note.
pub fn x7() -> Entry {
    line(
        "x7",
        "03:00:02.700",
        O,
        "2026-12-10T03:00:09.000Z gap bytes=5 lines=1",
        74,
    )
    .written(J_X7)
}

/// The letter `e` and the combining accent U+0301.
pub fn x8() -> Entry {
    line("x8", "03:00:02.800", O, "cafe\u{301}", 36).written(J_X8)
}

/// The one character U+00E9.
pub fn x9() -> Entry {
    line("x9", "03:00:02.900", O, "caf\u{e9}", 35).written(J_X9)
}

pub fn l1() -> Entry {
    line("l1", "03:00:03.000", O, &"a".repeat(16_384), 16_414)
}

pub fn l2() -> Entry {
    part("l2", "03:00:03.000", O, &"b".repeat(16_384), 16_414)
}

pub fn l3() -> Entry {
    part("l3", "03:00:03.000", O, &"c".repeat(100), 130)
}

pub fn l4() -> Entry {
    line("l4", "03:00:03.500", E, "after the long line", 49)
}

/// A first part of a line, with a space at its end.
pub fn h1() -> Entry {
    line("h1", "03:00:02.500", O, "connecting as ", 44).written(J_H1)
}

pub fn h2() -> Entry {
    part("h2", "03:00:05.500", O, "portal-reader", 43).written(J_H2)
}

pub fn h3() -> Entry {
    line("h3", "03:00:05.600", O, "connected", 39)
}

pub fn q() -> Entry {
    line("q", "03:00:02.000", O, "tick", 34)
}

pub fn n() -> Entry {
    line("n", "03:00:02.000", O, "needle", 36)
}

pub fn big() -> Entry {
    line("big", "03:00:02.000", O, &"a".repeat(16_384), 16_414)
}

pub fn b1() -> Entry {
    line("b1", "03:01:04.200", O, "second try", 40)
}

pub fn t1() -> Entry {
    line("t1", "04:00:01.200", O, "transform started", 47)
}

pub fn t2() -> Entry {
    line("t2", "04:00:02.900", E, "error: connection reset", 53)
}

pub fn t3() -> Entry {
    line("t3", "04:01:03.100", O, "transform started", 47)
}

pub fn f1() -> Entry {
    line("f1", "2026-12-09T03:00:01.500Z", E, "fetch failed: 503", 47)
}

pub fn m1() -> Entry {
    line(
        "m1",
        "2026-12-09T03:00:05.200Z",
        O,
        "moved 3 files to quarantine",
        57,
    )
}

pub fn s1() -> Entry {
    line("s1", "03:00:02.500", O, "sandbox run", 41)
}

/// A note of `u64::MAX − 31` bytes: more than one line can hold.
pub fn gx() -> Entry {
    note("gx", "03:00:05.100", 18_446_744_073_709_551_584, 1, 64).written(J_GX)
}

/// `bad(t)` of the test cases: a line with a line feed at byte 3, which `LogEntry::encode`
/// refuses. The time is `hh:mm:ss.mmm` of 2026-12-10, or a whole timestamp.
pub fn bad_at(time: &str) -> Entry {
    line("bad", time, O, "two\nlines", 0)
}

/// `bad` of the test cases.
pub fn bad() -> Entry {
    bad_at("03:00:03.000")
}

/// `X` of the test cases: the time of the notes that the cases of the check write out.
pub fn x() -> Timestamp {
    at("03:00:05.100")
}

/// `a.x.y.z`: the calls that add these entries, in this order.
pub fn with(attempt: AttemptSeed, entries: &[Entry]) -> AttemptSeed {
    entries
        .iter()
        .fold(attempt, |attempt, entry| entry.on(attempt))
}

/// `x×n` of the test cases: the entry `x`, `n` times.
pub fn times(entry: Entry, number: u64) -> Vec<Entry> {
    vec![entry; count(number)]
}

// ---------------------------------------------------------------------------------------
// The logs
// ---------------------------------------------------------------------------------------

/// A log of the table of the test cases: its entries, the position of each, and its end.
#[derive(Debug, Clone)]
pub struct Log {
    /// The name of the log in the test cases.
    pub name: &'static str,
    pub entries: Vec<Entry>,
    /// The position of each entry.
    pub positions: Vec<u64>,
    /// The end of the log.
    pub end: u64,
}

impl Log {
    /// A log with the positions and the end that the table writes.
    fn of(name: &'static str, entries: Vec<Entry>, positions: &[u64], end: u64) -> Log {
        assert_eq!(
            entries.len(),
            positions.len(),
            "the log {name} has a position for each entry"
        );
        Log {
            name,
            entries,
            positions: positions.to_vec(),
            end,
        }
    }

    /// A log of lines whose positions the test cases give as a formula: every position
    /// follows from the bytes of the lines before it.
    fn summed(name: &'static str, entries: Vec<Entry>) -> Log {
        let mut positions = Vec::with_capacity(entries.len());
        let mut end = 0;
        for entry in &entries {
            assert!(
                !entry.is_note(),
                "the positions of the log {name} with a note are written, not summed"
            );
            positions.push(end);
            end += entry.bytes;
        }
        Log {
            name,
            entries,
            positions,
            end,
        }
    }

    /// `L(a)` of the test cases: the attempt with this log.
    pub fn on(&self, attempt: AttemptSeed) -> AttemptSeed {
        with(attempt, &self.entries)
    }

    /// The number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// “All of `L`”: every entry with its position.
    pub fn all(&self) -> Vec<Item> {
        self.from(0)
    }

    /// The entries from the entry number `first` on, each with its position.
    pub fn from(&self, first: usize) -> Vec<Item> {
        self.range(first, self.len())
    }

    /// The entries number `first` to `last − 1`, each with its position.
    pub fn range(&self, first: usize, last: usize) -> Vec<Item> {
        self.entries[first..last]
            .iter()
            .cloned()
            .zip(self.positions[first..last].iter().copied())
            .collect()
    }

    /// “All of `L`” as an answer: every entry with its position, the end of `L` as `next`, and
    /// no more.
    pub fn whole(&self) -> Expected {
        got(self.all(), self.end)
    }

    /// The position of the note, when the log has one.
    pub fn note_at(&self) -> Option<u64> {
        self.entries
            .iter()
            .position(Entry::is_note)
            .map(|index| self.positions[index])
    }
}

/// `E1` of the test cases.
pub fn log_e1() -> Log {
    Log::of("E1", vec![e1(), e2(), e3()], &[0, 45, 97], 131)
}

/// `E2` of the test cases.
pub fn log_e2() -> Log {
    Log::of(
        "E2",
        vec![e1(), e2(), e3(), e4(), e5()],
        &[0, 45, 97, 131, 176],
        214,
    )
}

/// `E3` of the test cases: `E2` after the wrapper has dropped `e2` and `e3` and written `e6`.
pub fn log_e3() -> Log {
    Log::of(
        "E3",
        vec![e1(), g3(), e4(), e5(), e6()],
        &[0, 45, 131, 176, 214],
        244,
    )
}

/// `E4` of the test cases: `E3` after the wrapper has dropped `e4` too and written `e7`.
pub fn log_e4() -> Log {
    Log::of(
        "E4",
        vec![e1(), g4(), e5(), e6(), e7()],
        &[0, 45, 176, 214, 244],
        277,
    )
}

/// `TXT` of the test cases.
pub fn txt() -> Log {
    Log::of(
        "TXT",
        vec![x1(), x2(), x3(), x4(), x5(), x6(), x7(), x8(), x9()],
        &[0, 62, 114, 155, 196, 226, 289, 363, 399],
        434,
    )
}

/// `LONG` of the test cases: one line of 32 868 bytes in three entries, and a line after it.
pub fn long() -> Log {
    Log::of(
        "LONG",
        vec![l1(), l2(), l3(), l4()],
        &[0, 16_414, 32_828, 32_958],
        33_007,
    )
}

/// `HELD1` of the test cases.
pub fn held1() -> Log {
    Log::of("HELD1", vec![h1()], &[0], 44)
}

/// `HELD2` of the test cases: a later version of `HELD1`.
pub fn held2() -> Log {
    Log::of("HELD2", vec![h1(), h2(), h3()], &[0, 44, 87], 126)
}

/// `NOTE_ONLY` of the test cases.
pub fn note_only() -> Log {
    Log::of("NOTE_ONLY", vec![g3()], &[0], 86)
}

/// `NOTE_FIRST` of the test cases.
pub fn note_first() -> Log {
    Log::of("NOTE_FIRST", vec![g3(), e4()], &[0, 86], 131)
}

/// `NOTE_LAST` of the test cases.
pub fn note_last() -> Log {
    Log::of("NOTE_LAST", vec![e1(), g3()], &[0, 45], 131)
}

/// `EDGE` of the test cases: the log with the largest end.
pub fn edge() -> Log {
    Log::of(
        "EDGE",
        vec![gx(), e6()],
        &[0, 18_446_744_073_709_551_584],
        18_446_744_073_709_551_614,
    )
}

/// `MANY` of the test cases: `q×1001`, at the positions `34 × k`, with the end 34034.
pub fn many() -> Log {
    let log = Log::summed("MANY", times(q(), 1001));
    assert_eq!(log.end, 34_034, "the end of MANY by the table");
    log
}

/// `BIG` of the test cases: `big×65`, at the positions `16414 × k`, with the end 1066910.
pub fn big_log() -> Log {
    let log = Log::summed("BIG", times(big(), 65));
    assert_eq!(log.end, 1_066_910, "the end of BIG by the table");
    log
}

/// A log of the lines `q` and `n`, for the cases 22 to 25.
pub fn lines_of(name: &'static str, parts: Vec<Vec<Entry>>) -> Log {
    Log::summed(name, parts.concat())
}

/// `SCAN(L)` of the test cases: `q×(L+1+S)`, `n`.
pub fn scan(l: u64) -> Log {
    lines_of("SCAN", vec![times(q(), l + 1 + slack()), vec![n()]])
}

/// `NEAR(L)` of the test cases: `q×(L+S)`, `n`.
pub fn near(l: u64) -> Log {
    lines_of("NEAR", vec![times(q(), l + slack()), vec![n()]])
}

/// `PART(L)` of the test cases: `n`, `q×(L+S)`, `n`.
pub fn part_log(l: u64) -> Log {
    lines_of("PART", vec![vec![n()], times(q(), l + slack()), vec![n()]])
}

/// `FULL(L)` of the test cases: `n×L`, `q×(S+1)`, `n`.
pub fn full(l: u64) -> Log {
    lines_of(
        "FULL",
        vec![times(n(), l), times(q(), slack() + 1), vec![n()]],
    )
}

/// `DRY(L)` of the test cases: `q×(L+2+S)`.
pub fn dry(l: u64) -> Log {
    lines_of("DRY", vec![times(q(), l + 2 + slack())])
}

// ---------------------------------------------------------------------------------------
// The seed with several steps
// ---------------------------------------------------------------------------------------

/// The first attempt of `transform` of `R_RR`, without its log.
pub fn rr_first() -> AttemptSeed {
    AttemptSeed::new(1, at("04:00:01.000"))
        .ended_at(at("04:00:03.000"))
        .exit_code(3)
        .reason(FailureReason::ExitCode)
}

/// The second attempt of `transform` of `R_RR`, without its log.
pub fn rr_second() -> AttemptSeed {
    AttemptSeed::new(2, at("04:01:03.000"))
}

/// `R_RR` of the test cases with these two attempts of `transform`: a rerun whose step `fetch`
/// is reused and whose step `transform` is at its second attempt.
pub fn r_rr_with(first: AttemptSeed, second: AttemptSeed) -> RunSeed {
    RunSeed::new(&rr(), 7, YL, RunStatus::Running, day())
        .rerun("alice", &ro().run_id, &step("transform"), 2)
        .step(StepSeed::new(step("fetch"), StepStatus::Reused).reused_from(&ro().run_id))
        .step(
            StepSeed::new(step("transform"), StepStatus::Running)
                .attempt(first)
                .attempt(second),
        )
}

/// `R_RR` of the test cases.
pub fn r_rr() -> RunSeed {
    r_rr_with(with(rr_first(), &[t1(), t2()]), with(rr_second(), &[t3()]))
}

/// The attempt of `fetch` of `R_RF`, without its log.
pub fn rf_fetch() -> AttemptSeed {
    AttemptSeed::new(1, ts("2026-12-09T03:00:01.000Z"))
        .ended_at(ts("2026-12-09T03:00:04.000Z"))
        .exit_code(3)
        .reason(FailureReason::ExitCode)
}

/// The attempt of `on_failure.0` of `R_RF`, without its log.
pub fn rf_hook() -> AttemptSeed {
    AttemptSeed::new(1, ts("2026-12-09T03:00:05.000Z"))
        .ended_at(ts("2026-12-09T03:00:05.500Z"))
        .exit_code(0)
}

/// `R_RF` of the test cases with these attempts of `fetch` and of `on_failure.0`: a run that
/// failed at its first step and ran its hook.
pub fn r_rf_with(fetch: AttemptSeed, hook: AttemptSeed) -> RunSeed {
    let fetch_failed = || NotRunReason::StepFailed {
        step: step("fetch"),
    };
    RunSeed::new(&rf(), 7, YL, RunStatus::Failed, prev())
        .started_at(ts("2026-12-09T03:00:00.400Z"))
        .ended_at(ts("2026-12-09T03:00:06.000Z"))
        .step(StepSeed::new(step("fetch"), StepStatus::Failed).attempt(fetch))
        .step(StepSeed::new(step("transform"), StepStatus::NotRun).not_run(fetch_failed()))
        .step(StepSeed::new(step("load"), StepStatus::NotRun).not_run(fetch_failed()))
        .step(StepSeed::new(key("on_failure.0"), StepStatus::Success).attempt(hook))
}

/// `R_RF` of the test cases.
pub fn r_rf() -> RunSeed {
    r_rf_with(with(rf_fetch(), &[f1()]), with(rf_hook(), &[m1()]))
}

/// `R_RS` of the test cases with this attempt of `fetch`.
pub fn r_rs_with(attempt: AttemptSeed) -> RunSeed {
    RunSeed::new(&rs(), 1, YL, RunStatus::Running, day())
        .manual("erin")
        .step(StepSeed::new(step("fetch"), StepStatus::Running).attempt(attempt))
}

/// `R_RS` of the test cases.
pub fn r_rs() -> RunSeed {
    r_rs_with(with(a(), &[s1()]))
}

/// `USERS.run(r_rr).run(r_rf).run(r_rs).unusable_run(&DEAD)`.
fn steps_of(r_rr: RunSeed, r_rf: RunSeed, r_rs: RunSeed) -> Seed {
    users().run(r_rr).run(r_rf).run(r_rs).unusable_run(&dead())
}

/// `STEPS` of the test cases. The positions of its logs: `t1` 0, `t2` 47, end 100; `t3` 0,
/// end 47; `f1` 0, end 47; `m1` 0, end 57; `s1` 0, end 41.
pub fn steps() -> Seed {
    steps_of(r_rr(), r_rf(), r_rs())
}

/// `without` of case 39: `STEPS` built again with no call of `line`, `continued`, `gap` and
/// `without_log`.
pub fn steps_without_logs() -> Seed {
    steps_of(
        r_rr_with(rr_first(), rr_second()),
        r_rf_with(rf_fetch(), rf_hook()),
        r_rs_with(a()),
    )
}

/// `ORD` of the test cases: `STEPS.run(run_done(A.without_log()))`.
pub fn ord() -> Seed {
    steps().run(run_done(a().without_log()))
}

/// `REUSE` of the test cases: `STEPS.run(run_done(E1(A)))`, the run `RO`, which the step
/// `fetch` of `RR` is reused from, with a log for its own step `fetch`.
pub fn reuse() -> Seed {
    steps().run(run_done(log_e1().on(a())))
}

/// `REQ` of the test cases: the run of `one(E2(A))` with a cancel request.
pub fn req() -> Seed {
    users().run(run_of(log_e2().on(a())).request(
        RunRequestKind::Cancel,
        "carol",
        ts("2026-12-10T03:00:04.500Z"),
    ))
}

/// `RETRY` of case 6: a log of an attempt that has ended in a step that waits.
pub fn retry() -> Seed {
    users().run(
        run_start().step(
            StepSeed::new(step("fetch"), StepStatus::WaitingForRetry)
                .retry_at(ts("2026-12-10T03:01:04.000Z"))
                .attempt(failed(log_e1().on(a()))),
        ),
    )
}

/// An attempt that ended at 03:00:04 with the exit code 3.
pub fn failed(attempt: AttemptSeed) -> AttemptSeed {
    attempt
        .ended_at(at("03:00:04.000"))
        .exit_code(3)
        .reason(FailureReason::ExitCode)
}

/// `SIX` of the test cases: `USERS` with six runs, `SIX(0)` to `SIX(5)`, with the statuses
/// `queued`, `running`, `needs_attention`, `success`, `failed` and `cancelled`. `SIX(0)` has no
/// step state, and each of the others a log `E1` for its step `fetch`.
pub fn six() -> Seed {
    let statuses = [
        RunStatus::Queued,
        RunStatus::Running,
        RunStatus::NeedsAttention,
        RunStatus::Success,
        RunStatus::Failed,
        RunStatus::Cancelled,
    ];
    let fetch = |status: StepStatus, attempt: AttemptSeed| {
        StepSeed::new(step("fetch"), status).attempt(attempt)
    };
    let mut seed = users();
    for (k, status) in statuses.into_iter().enumerate() {
        let mut run = RunSeed::new(&six_run(k), 7, YL, status, day()).manual("alice");
        if k >= 3 {
            run = run.ended_at(at("03:00:08.000"));
        }
        run = match k {
            0 => run,
            1 => run.step(fetch(StepStatus::Running, log_e1().on(a()))),
            4 => run.step(fetch(
                StepStatus::Failed,
                log_e1()
                    .on(a())
                    .ended_at(at("03:00:07.000"))
                    .exit_code(3)
                    .reason(FailureReason::ExitCode),
            )),
            _ => run.step(fetch(StepStatus::Success, done(log_e1().on(a())))),
        };
        seed = seed.run(run);
    }
    seed
}

/// `WF` of the test cases: `one(E2(A))` and `R_RS`, with a record for the workflow in each of
/// the two spaces, and the workflow of `team` paused.
pub fn wf() -> Seed {
    one(log_e2().on(a()))
        .run(r_rs())
        .workflow(record(AW_L), YL)
        .workflow(record(AW_S), YL)
        .paused(paused(PP))
}
