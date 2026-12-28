//! Helpers shared by the test modules of this task: the conventions of `test-cases.md`, the
//! examples of section 7 of the specification and the reading procedure of its section 5.9.

use pero_contracts::Timestamp;
use pero_contracts::step_log::{
    LogEntry, LogGap, LogHeader, LogLine, LogMap, LogPosition, LogStream, MAX_GAP_LEN,
    MAX_HEADER_LEN,
};

/// `ts("…")` of the test cases: the timestamp that the text names.
pub fn ts(text: &str) -> Timestamp {
    match text.parse::<Timestamp>() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("{text:?} is not a timestamp: {error}"),
    }
}

/// `pos(n)` of the test cases.
pub fn pos(bytes: u64) -> LogPosition {
    LogPosition::new(bytes)
}

/// The `LogLine` with these members.
pub fn log_line(at: &str, stream: LogStream, continued: bool, text: &str) -> LogLine {
    LogLine {
        at: ts(at),
        stream,
        continued,
        text: text.to_string(),
    }
}

/// `line(at, stream, continued, text)` of the test cases.
pub fn line(at: &str, stream: LogStream, continued: bool, text: &str) -> LogEntry {
    LogEntry::Line(log_line(at, stream, continued, text))
}

/// The `LogGap` with these members: “the note” of an entry `gap(..)`.
pub fn note(at: &str, bytes: u64, lines: u64) -> LogGap {
    LogGap {
        at: ts(at),
        bytes,
        lines,
    }
}

/// `gap(at, bytes, lines)` of the test cases.
pub fn gap(at: &str, bytes: u64, lines: u64) -> LogEntry {
    LogEntry::Gap(note(at, bytes, lines))
}

/// “The bytes of an entry”: what `encode` appends to an empty `Vec`.
pub fn bytes_of(entry: &LogEntry) -> Vec<u8> {
    let mut out = Vec::new();
    if let Err(error) = entry.encode(&mut out) {
        panic!("{entry:?} was not encoded: {error}");
    }
    out
}

/// The members of an entry that is a line of output.
pub fn members(entry: &LogEntry) -> &LogLine {
    match entry {
        LogEntry::Line(line) => line,
        LogEntry::Gap(gap) => panic!("{gap:?} is a note, not a line of output"),
    }
}

/// `text` repeated `count` times.
pub fn repeat(text: &str, count: usize) -> String {
    text.repeat(count)
}

/// “`P`” of the test cases: a prefix of 29 bytes for a line of standard output.
pub const P: &str = "2026-12-10T03:00:02.500Z out ";

/// “`N`” of the test cases: a prefix of 29 bytes for a note.
pub const N: &str = "2026-12-10T03:07:40.000Z gap ";

// The lines of the entries e1 to e7 and of the notes g3 and g4, without a line feed
// (specification, section 7). The line of e6 ends with a space.
pub const E1_LINE: &str = "2026-12-10T03:00:02.500Z out fetching page 1";
pub const E2_LINE: &str = "2026-12-10T03:00:02.731Z err warning: slow response";
pub const E3_LINE: &str = "2026-12-10T03:00:03.004Z out done";
pub const E4_LINE: &str = "2026-12-10T03:00:04.000Z out fetching page 2";
pub const E5_LINE: &str = "2026-12-10T03:00:04.250Z out+ (retry)";
pub const E6_LINE: &str = "2026-12-10T03:00:05.000Z err ";
pub const E7_LINE: &str = "2026-12-10T03:00:06.000Z out bye";
pub const G3_LINE: &str = "2026-12-10T03:00:05.100Z gap bytes=86 lines=2";
pub const G4_LINE: &str = "2026-12-10T03:00:06.100Z gap bytes=131 lines=3";

pub fn e1() -> LogEntry {
    line(
        "2026-12-10T03:00:02.500Z",
        LogStream::Out,
        false,
        "fetching page 1",
    )
}

pub fn e2() -> LogEntry {
    line(
        "2026-12-10T03:00:02.731Z",
        LogStream::Err,
        false,
        "warning: slow response",
    )
}

pub fn e3() -> LogEntry {
    line("2026-12-10T03:00:03.004Z", LogStream::Out, false, "done")
}

pub fn e4() -> LogEntry {
    line(
        "2026-12-10T03:00:04.000Z",
        LogStream::Out,
        false,
        "fetching page 2",
    )
}

pub fn e5() -> LogEntry {
    line("2026-12-10T03:00:04.250Z", LogStream::Out, true, " (retry)")
}

pub fn e6() -> LogEntry {
    line("2026-12-10T03:00:05.000Z", LogStream::Err, false, "")
}

pub fn e7() -> LogEntry {
    line("2026-12-10T03:00:06.000Z", LogStream::Out, false, "bye")
}

/// The note of g3, which stands for e2 and e3.
pub fn g3_note() -> LogGap {
    note("2026-12-10T03:00:05.100Z", 86, 2)
}

pub fn g3() -> LogEntry {
    LogEntry::Gap(g3_note())
}

/// The note of g4, which stands for e2, e3 and e4.
pub fn g4_note() -> LogGap {
    note("2026-12-10T03:00:06.100Z", 131, 3)
}

pub fn g4() -> LogEntry {
    LogEntry::Gap(g4_note())
}

/// One line of output of the examples.
pub struct Example {
    pub name: &'static str,
    pub entry: LogEntry,
    /// Its line in the file, without the line feed.
    pub line: &'static str,
    /// The number of bytes of the line with its line feed.
    pub len: usize,
    /// Its position in the log.
    pub position: u64,
}

/// The table of e1 to e7 of section 7 of the specification.
pub fn examples() -> Vec<Example> {
    let example = |name, entry, line, len, position| Example {
        name,
        entry,
        line,
        len,
        position,
    };
    vec![
        example("e1", e1(), E1_LINE, 45, 0),
        example("e2", e2(), E2_LINE, 52, 45),
        example("e3", e3(), E3_LINE, 34, 97),
        example("e4", e4(), E4_LINE, 45, 131),
        example("e5", e5(), E5_LINE, 38, 176),
        example("e6", e6(), E6_LINE, 30, 214),
        example("e7", e7(), E7_LINE, 33, 244),
    ]
}

// The files E1 to E4 of section 7 of the specification: every line with its line feed and
// nothing else.

/// E1: 142 bytes, the end of the log is 131.
pub const FILE_E1: &str = concat!(
    "pero-log 1\n",
    "2026-12-10T03:00:02.500Z out fetching page 1\n",
    "2026-12-10T03:00:02.731Z err warning: slow response\n",
    "2026-12-10T03:00:03.004Z out done\n",
);

/// E2: 225 bytes, the end of the log is 214.
pub const FILE_E2: &str = concat!(
    "pero-log 1\n",
    "2026-12-10T03:00:02.500Z out fetching page 1\n",
    "2026-12-10T03:00:02.731Z err warning: slow response\n",
    "2026-12-10T03:00:03.004Z out done\n",
    "2026-12-10T03:00:04.000Z out fetching page 2\n",
    "2026-12-10T03:00:04.250Z out+ (retry)\n",
);

/// E3: 222 bytes, the end of the log is 244. The last line ends with a space.
pub const FILE_E3: &str = concat!(
    "pero-log 1 gap=45\n",
    "2026-12-10T03:00:02.500Z out fetching page 1\n",
    "2026-12-10T03:00:05.100Z gap bytes=86 lines=2\n",
    "2026-12-10T03:00:04.000Z out fetching page 2\n",
    "2026-12-10T03:00:04.250Z out+ (retry)\n",
    "2026-12-10T03:00:05.000Z err \n",
);

/// E4: 211 bytes, the end of the log is 277. The line of e6 ends with a space.
pub const FILE_E4: &str = concat!(
    "pero-log 1 gap=45\n",
    "2026-12-10T03:00:02.500Z out fetching page 1\n",
    "2026-12-10T03:00:06.100Z gap bytes=131 lines=3\n",
    "2026-12-10T03:00:04.250Z out+ (retry)\n",
    "2026-12-10T03:00:05.000Z err \n",
    "2026-12-10T03:00:06.000Z out bye\n",
);

/// One of the files E1 to E4.
pub struct ExampleFile {
    pub name: &'static str,
    pub bytes: &'static [u8],
    /// The length of the file in bytes.
    pub len: usize,
    /// The length of its header in bytes, with the line feed.
    pub header_len: usize,
    /// The position that its header names.
    pub gap_at: Option<u64>,
    /// The end of the log.
    pub end: u64,
    /// The entries after the header.
    pub entries: Vec<LogEntry>,
}

/// E1 to E4, in the order of time. Checks the length of each, so that a lost space at the end
/// of the line of e6 is noticed.
pub fn example_files() -> Vec<ExampleFile> {
    let files = vec![
        ExampleFile {
            name: "E1",
            bytes: FILE_E1.as_bytes(),
            len: 142,
            header_len: 11,
            gap_at: None,
            end: 131,
            entries: vec![e1(), e2(), e3()],
        },
        ExampleFile {
            name: "E2",
            bytes: FILE_E2.as_bytes(),
            len: 225,
            header_len: 11,
            gap_at: None,
            end: 214,
            entries: vec![e1(), e2(), e3(), e4(), e5()],
        },
        ExampleFile {
            name: "E3",
            bytes: FILE_E3.as_bytes(),
            len: 222,
            header_len: 18,
            gap_at: Some(45),
            end: 244,
            entries: vec![e1(), g3(), e4(), e5(), e6()],
        },
        ExampleFile {
            name: "E4",
            bytes: FILE_E4.as_bytes(),
            len: 211,
            header_len: 18,
            gap_at: Some(45),
            end: 277,
            entries: vec![e1(), g4(), e5(), e6(), e7()],
        },
    ];
    for file in &files {
        assert_eq!(file.bytes.len(), file.len, "the length of {}", file.name);
    }
    files
}

/// The lines of a log file after its header, each without its line feed.
pub fn lines_after_header(file: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = file.split(|byte| *byte == b'\n').collect();
    let after_last_line_feed = lines.pop();
    assert_eq!(
        after_last_line_feed,
        Some(&[][..]),
        "the file must end with a line feed"
    );
    assert!(!lines.is_empty(), "the file has no header");
    lines.remove(0);
    lines
}

// The entries in JSON of section 7 of the specification.

/// C1, the entry e1.
pub const C1: &str = r#"{"kind":"line","at":"2026-12-10T03:00:02.500Z","stream":"out","continued":false,"text":"fetching page 1"}"#;

/// C2, the entry e5.
pub const C2: &str = r#"{"kind":"line","at":"2026-12-10T03:00:04.250Z","stream":"out","continued":true,"text":" (retry)"}"#;

/// C3, the note g3.
pub const C3: &str = r#"{"kind":"gap","at":"2026-12-10T03:00:05.100Z","bytes":86,"lines":2}"#;

/// What the procedure of section 5.9 of the specification gives for one file and one position.
pub struct Reading {
    /// The offset at which reading starts: step 3 of the procedure.
    pub start_offset: u64,
    /// The entries, each with its position.
    pub entries: Vec<(LogPosition, LogEntry)>,
    /// The position to continue from.
    pub next: LogPosition,
}

fn to_usize(number: u64) -> usize {
    match usize::try_from(number) {
        Ok(number) => number,
        Err(_) => panic!("{number} does not fit an offset in memory"),
    }
}

fn to_u64(number: usize) -> u64 {
    match u64::try_from(number) {
        Ok(number) => number,
        Err(_) => panic!("{number} does not fit an offset in a file"),
    }
}

/// The steps 1 to 3 of the procedure of section 5.9 of the specification: the length of the
/// header, the map of the file, and the offset at which reading starts for `after`. Nothing
/// is checked about that offset.
pub fn start_of_reading(file: &[u8], after: LogPosition) -> (usize, LogMap, u64) {
    // Step 1: the header.
    let start = &file[..file.len().min(MAX_HEADER_LEN)];
    let (header, header_len) = match LogHeader::decode(start) {
        Ok(decoded) => decoded,
        Err(error) => panic!("the header was not read: {error}"),
    };

    // Step 2: the map, with the note when the header names one.
    let map = match header.gap_at {
        None => LogMap::without_gap(header_len),
        Some(at) => {
            let note_offset = header_len + to_usize(at.get());
            assert!(
                note_offset <= file.len(),
                "the header names a note beyond the end of the file"
            );
            let window = &file[note_offset..file.len().min(note_offset + MAX_GAP_LEN)];
            let Some(line_feed) = window.iter().position(|byte| *byte == b'\n') else {
                panic!("no line feed among the MAX_GAP_LEN bytes at the place of the note");
            };
            match LogEntry::decode(&window[..line_feed]) {
                Ok(LogEntry::Gap(note)) => LogMap::with_gap(header_len, at, &note),
                other => panic!("the line at the place of the note is {other:?}"),
            }
        }
    };

    // Step 3: where reading starts.
    (header_len, map, map.offset_of(after))
}

/// The procedure of section 5.9 of the specification, with what it passes through on the way.
/// `file` is one version of a log file that has its header, and `after` a position that
/// statement F3 allows for it.
pub fn read(file: &[u8], after: LogPosition) -> Reading {
    let (header_len, map, start_offset) = start_of_reading(file, after);

    // Step 3 promises this for a file that keeps the rules of F6 and a position that F3
    // allows; every file and every position of the test cases is such.
    let mut offset = to_usize(start_offset);
    assert!(
        offset <= file.len(),
        "reading starts at the offset {offset}, beyond the end of a file of {} bytes",
        file.len()
    );
    assert!(
        offset == header_len || (offset > 0 && file[offset - 1] == b'\n'),
        "reading starts at the offset {offset}, which is not the start of an entry"
    );

    // Step 4: every complete line from there on.
    let mut entries = Vec::new();
    while let Some(len) = file[offset..].iter().position(|byte| *byte == b'\n') {
        let line = &file[offset..offset + len];
        let entry = match LogEntry::decode(line) {
            Ok(entry) => entry,
            Err(error) => panic!("the line at the offset {offset} was not read: {error}"),
        };
        entries.push((map.position_of(to_u64(offset)), entry));
        offset += len + 1;
    }

    // Step 5: the bytes after the last line feed are not read.
    Reading {
        start_offset,
        entries,
        next: map.position_of(to_u64(offset)),
    }
}

/// `read_after(file, after)` of the test cases: the pairs of a position and an entry, and the
/// position to continue from.
pub fn read_after(file: &[u8], after: LogPosition) -> (Vec<(LogPosition, LogEntry)>, LogPosition) {
    let reading = read(file, after);
    (reading.entries, reading.next)
}

/// The expected pairs of `read_after`, written as in the test cases: `45: e2`.
pub fn pairs<const COUNT: usize>(pairs: [(u64, LogEntry); COUNT]) -> Vec<(LogPosition, LogEntry)> {
    pairs
        .into_iter()
        .map(|(position, entry)| (pos(position), entry))
        .collect()
}
