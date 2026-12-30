//! Helpers shared by the test modules of this target: the conventions of `test-cases.md`
//! (“Conventions of cases 1 to 22”).
//!
//! [`Reference`] is what a test compares the product with. It is written from CF2 to CF4 of
//! the specification in the plainest way and shares no code with the product.

use std::fs::{self, File};
use std::io::{Read as _, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use pero_contracts::Timestamp;
use pero_contracts::step_log::{
    LogEntry, LogGap, LogHeader, LogMap, LogPosition, LogStream, MAX_GAP_LEN, MAX_HEADER_LEN,
    encode_line,
};
use pero_wrapper::LogFile;
use tempfile::TempDir;

/// `HEADER`: the 11 bytes `pero-log 1` and a line feed.
pub const HEADER: &[u8] = b"pero-log 1\n";

/// `SMALL`: 65 536, the smallest cap. With it `Q` is 16 384 and `C − Q` is 49 152.
pub const SMALL: u64 = 65_536;

/// The longest entry, with its line feed: `MAX_LINE_LEN + 1` of the log format.
pub const LONGEST: usize = 16_414;

/// T0 of the test cases: `2026-12-25T03:00:00.000Z`.
pub fn t0() -> Timestamp {
    match "2026-12-25T03:00:00.000Z".parse() {
        Ok(timestamp) => timestamp,
        Err(error) => panic!("T0 is not a timestamp: {error}"),
    }
}

/// “T0 + i ms”.
pub fn t0_plus_ms(i: u64) -> Timestamp {
    let millis = t0().as_unix_millis() + i64::try_from(i).unwrap();
    Timestamp::from_unix_millis(millis).unwrap()
}

/// Bytes as text, for the message of a failed comparison.
pub fn shown(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    if text.len() > 200 {
        let start: String = text.chars().take(200).collect();
        format!("{start:?}… ({} bytes)", bytes.len())
    } else {
        format!("{text:?}")
    }
}

/// Compares bytes. When they differ, the message names the first byte that differs and shows
/// the two texts from there.
#[track_caller]
pub fn assert_bytes(actual: &[u8], expected: &[u8]) {
    if actual == expected {
        return;
    }
    let same = actual
        .iter()
        .zip(expected)
        .take_while(|(left, right)| left == right)
        .count();
    panic!(
        "the bytes are {} long, expected {}; they differ from the byte {same} on: {} against the expected {}",
        actual.len(),
        expected.len(),
        shown(&actual[same..]),
        shown(&expected[same..])
    );
}

// The entries, the note and the header.

/// `entry(i, n)`: a line of output of exactly `n` bytes with its line feed, for the time
/// T0 + i ms, the stream `Out` when i is even and `Err` when it is odd, not continued, with
/// a text of `n − 30` bytes, all of them the lower-case letter with the number `i mod 26`.
pub fn entry(i: u64, n: usize) -> Vec<u8> {
    assert!(
        (30..=LONGEST).contains(&n),
        "an entry has 30 to 16 414 bytes, not {n}"
    );
    let stream = if i % 2 == 0 {
        LogStream::Out
    } else {
        LogStream::Err
    };
    let letter = char::from(b'a' + u8::try_from(i % 26).unwrap());
    let text = letter.to_string().repeat(n - 30);
    let mut out = Vec::new();
    encode_line(&mut out, t0_plus_ms(i), stream, false, &text).unwrap();
    assert_eq!(out.len(), n);
    out
}

/// The entries `entry(i, 1000)` for the numbers of `numbers`, joined.
pub fn thousands(numbers: std::ops::RangeInclusive<u64>) -> Vec<u8> {
    numbers.flat_map(|i| entry(i, 1_000)).collect()
}

/// The note for this time, these bytes and these lines.
pub fn note_at(at: Timestamp, bytes: u64, lines: u64) -> Vec<u8> {
    let mut out = Vec::new();
    match LogEntry::Gap(LogGap { at, bytes, lines }).encode(&mut out) {
        Ok(()) => out,
        Err(error) => panic!("a note for {bytes} bytes and {lines} lines: {error}"),
    }
}

/// `note(i, bytes, lines)`: the note with the time T0 + i ms.
pub fn note(i: u64, bytes: u64, lines: u64) -> Vec<u8> {
    note_at(t0_plus_ms(i), bytes, lines)
}

/// `header(g)`: the header that names a note at the position `g`.
pub fn header(g: u64) -> Vec<u8> {
    let mut out = Vec::new();
    LogHeader {
        gap_at: Some(LogPosition::new(g)),
    }
    .encode(&mut out);
    out
}

/// One entry that a test appended, as the reference and the tests keep it.
#[derive(Debug, Clone)]
pub enum Entry {
    /// `entry(i, n)`. Its bytes are made anew whenever they are needed, so a long list of
    /// such entries takes little room (design review 1, F4).
    Numbered { i: u64, n: usize },
    /// Any other entry: its bytes, with the line feed.
    Bytes(Vec<u8>),
}

impl Entry {
    /// The bytes of the entry, with its line feed.
    pub fn bytes(&self) -> Vec<u8> {
        match self {
            Entry::Numbered { i, n } => entry(*i, *n),
            Entry::Bytes(bytes) => bytes.clone(),
        }
    }

    /// The number of bytes of the entry, with its line feed.
    pub fn size(&self) -> u64 {
        match self {
            Entry::Numbered { n, .. } => *n as u64,
            Entry::Bytes(bytes) => bytes.len() as u64,
        }
    }

    /// The time of the entry, which must be a line of output: `at` of what
    /// `LogEntry::decode` gives for its bytes without the line feed (CE2).
    fn at(&self) -> Timestamp {
        let bytes = self.bytes();
        match LogEntry::decode(&bytes[..bytes.len() - 1]) {
            Ok(LogEntry::Line(line)) => line.at,
            other => panic!(
                "the reference was given an entry that is no line of output: {other:?}: {}",
                shown(&bytes)
            ),
        }
    }
}

/// The sum of the bytes of these entries.
pub fn size_of(entries: &[Entry]) -> u64 {
    entries.iter().map(Entry::size).sum()
}

/// The bytes of these entries, joined.
pub fn bytes_of(entries: &[Entry]) -> Vec<u8> {
    entries.iter().flat_map(Entry::bytes).collect()
}

// The reference.

/// What the reference keeps of the drops, once one was made.
#[derive(Debug, Clone, Copy)]
struct Cut {
    /// The number of entries of the head: `h` of CF4.
    head: usize,
    /// The index of the first entry of the tail: `t` of CF4, counted from 0.
    tail_from: usize,
    /// The index of the entry that caused the latest drop: `k` of CF4, counted from 0.
    caused_by: usize,
    /// The time of the note: the time of that entry.
    at: Timestamp,
}

/// The reference: the file of CF2 to CF4 for the entries it was given, as a list.
#[derive(Debug)]
pub struct Reference {
    /// `C`.
    cap: u64,
    /// Every entry that was appended, in order.
    all: Vec<Entry>,
    /// What the latest drop kept, once a drop was made.
    cut: Option<Cut>,
    /// How many drops were made.
    drops: usize,
}

impl Reference {
    /// The reference of a log with this cap, which is within the bounds of a cap, after its
    /// creation: `F(0)`.
    pub fn new(cap: u64) -> Reference {
        Reference {
            cap,
            all: Vec::new(),
            cut: None,
            drops: 0,
        }
    }

    /// `Q`: a quarter of the cap, by the division of whole numbers.
    fn quarter(&self) -> u64 {
        self.cap / 4
    }

    /// The parts of the file in front of its entries behind the head: the header, and the
    /// note when there is one.
    fn header_and_note(&self) -> (Vec<u8>, Vec<u8>) {
        match self.cut {
            None => (HEADER.to_vec(), Vec::new()),
            Some(cut) => {
                let dropped = &self.all[cut.head..cut.tail_from];
                (
                    header(size_of(&self.all[..cut.head])),
                    note_at(cut.at, size_of(dropped), dropped.len() as u64),
                )
            }
        }
    }

    /// The entries that the file holds, in the order of the file: each with its index in
    /// the list and its offset in the file.
    fn held(&self) -> Vec<(usize, u64)> {
        let (header, note) = self.header_and_note();
        let mut held = Vec::new();
        let mut offset = header.len() as u64;
        let (head, tail_from) = match self.cut {
            None => (self.all.len(), self.all.len()),
            Some(cut) => (cut.head, cut.tail_from),
        };
        for (index, entry) in self.all.iter().enumerate().take(head) {
            held.push((index, offset));
            offset += entry.size();
        }
        offset += note.len() as u64;
        for (index, entry) in self.all.iter().enumerate().skip(tail_from) {
            held.push((index, offset));
            offset += entry.size();
        }
        held
    }

    /// The number of bytes of the file.
    pub fn file_len(&self) -> u64 {
        let (header, note) = self.header_and_note();
        let entries: u64 = self
            .held()
            .iter()
            .map(|(index, _)| self.all[*index].size())
            .sum();
        header.len() as u64 + note.len() as u64 + entries
    }

    /// One more entry is appended. Returns whether it caused a drop.
    pub fn push(&mut self, entry: Entry) -> bool {
        // CF3: an entry that fits is appended.
        if self.file_len() + entry.size() <= self.cap {
            self.all.push(entry);
            return false;
        }

        // CF4: an entry that does not fit causes a drop.
        // The head: the longest run of the first entries that has at most `Q` bytes.
        let mut head = 0;
        let mut head_bytes = 0;
        while head < self.all.len() && head_bytes + self.all[head].size() <= self.quarter() {
            head_bytes += self.all[head].size();
            head += 1;
        }
        // The tail: from the first entry that the file holds behind its head and that begins
        // in the file at an offset of `C − Q` or more. When there is none, the tail is empty.
        let caused_by = self.all.len();
        let tail_from = self
            .held()
            .into_iter()
            .find(|(index, offset)| *index >= head && *offset >= self.cap - self.quarter())
            .map_or(caused_by, |(index, _)| index);

        self.cut = Some(Cut {
            head,
            tail_from,
            caused_by,
            at: entry.at(),
        });
        self.drops += 1;
        self.all.push(entry);
        true
    }

    /// The bytes of the file, built from the list.
    pub fn bytes(&self) -> Vec<u8> {
        let (header, note) = self.header_and_note();
        let (head, tail_from) = match self.cut {
            None => (self.all.len(), self.all.len()),
            Some(cut) => (cut.head, cut.tail_from),
        };
        [
            header,
            bytes_of(&self.all[..head]),
            note,
            bytes_of(&self.all[tail_from..]),
        ]
        .concat()
    }

    /// How many drops were made.
    pub fn drops(&self) -> usize {
        self.drops
    }

    /// The bytes of the head, once a drop was made.
    pub fn head_bytes(&self) -> u64 {
        match self.cut {
            Some(cut) => size_of(&self.all[..cut.head]),
            None => panic!("the reference made no drop"),
        }
    }

    /// The bytes of the tail that the latest drop kept: the entries from the first of the
    /// tail up to the one in front of the entry that caused the drop.
    pub fn kept_tail_bytes(&self) -> u64 {
        match self.cut {
            Some(cut) => size_of(&self.all[cut.tail_from..cut.caused_by]),
            None => panic!("the reference made no drop"),
        }
    }
}

// Reading a file as a reader does.

/// What `read_after` returns.
#[derive(Debug)]
pub struct Read {
    /// The header of the file.
    pub header: LogHeader,
    /// The length of the header, with its line feed.
    pub header_len: usize,
    /// The note that was read at the place that the header names, when it names one.
    pub note: Option<LogGap>,
    /// The entries after the position that was given, each with its position.
    pub entries: Vec<(LogPosition, LogEntry)>,
    /// The position to continue from.
    pub next: LogPosition,
}

impl Read {
    /// The entries that are lines of output, each with its position.
    pub fn lines(&self) -> Vec<(LogPosition, &pero_contracts::step_log::LogLine)> {
        self.entries
            .iter()
            .filter_map(|(position, entry)| match entry {
                LogEntry::Line(line) => Some((*position, line)),
                LogEntry::Gap(_) => None,
            })
            .collect()
    }

    /// The notes among the entries, each with its position.
    pub fn notes(&self) -> Vec<(LogPosition, LogGap)> {
        self.entries
            .iter()
            .filter_map(|(position, entry)| match entry {
                LogEntry::Gap(gap) => Some((*position, *gap)),
                LogEntry::Line(_) => None,
            })
            .collect()
    }
}

/// `read_after(file, after)`: the procedure of section 5.9 of the 015 specification, step by
/// step. `file` is the bytes of one version of a log file that has its header.
pub fn read_after(file: &[u8], after: LogPosition) -> Read {
    // 1. The header.
    let start = &file[..file.len().min(MAX_HEADER_LEN)];
    let (header, header_len) = match LogHeader::decode(start) {
        Ok(decoded) => decoded,
        Err(error) => panic!(
            "the file does not begin with a header: {error}: {}",
            shown(start)
        ),
    };

    // 2. The note, when the header names one, and the map.
    let (map, note) = match header.gap_at {
        None => (LogMap::without_gap(header_len), None),
        Some(at) => {
            let offset = header_len + usize::try_from(at.get()).unwrap();
            assert!(
                offset <= file.len(),
                "the header names a note at the offset {offset}, and the file has {} bytes",
                file.len()
            );
            let among = &file[offset..file.len().min(offset + MAX_GAP_LEN)];
            let Some(len) = among.iter().position(|byte| *byte == b'\n') else {
                panic!(
                    "no line feed among the {MAX_GAP_LEN} bytes at the offset {offset}, where the header names a note: {}",
                    shown(among)
                );
            };
            match LogEntry::decode(&among[..len]) {
                Ok(LogEntry::Gap(note)) => (LogMap::with_gap(header_len, at, &note), Some(note)),
                other => panic!(
                    "the line at the offset {offset}, where the header names a note, is no note: {other:?}: {}",
                    shown(&among[..len])
                ),
            }
        }
    };

    // 3. Where the reading starts.
    let mut offset = usize::try_from(map.offset_of(after)).unwrap();
    assert!(
        offset <= file.len(),
        "the position {after} is the offset {offset}, behind the end of the file of {} bytes",
        file.len()
    );

    // 4. Line by line, up to the last line feed.
    let mut entries = Vec::new();
    while let Some(len) = file[offset..].iter().position(|byte| *byte == b'\n') {
        let line = &file[offset..offset + len];
        let entry = match LogEntry::decode(line) {
            Ok(entry) => entry,
            Err(error) => panic!(
                "the line at the offset {offset} is no entry: {error}: {}",
                shown(line)
            ),
        };
        entries.push((map.position_of(offset as u64), entry));
        offset += len + 1;
    }

    // 5. The position to continue from. The bytes after the last line feed are not read.
    Read {
        header,
        header_len,
        note,
        entries,
        next: map.position_of(offset as u64),
    }
}

/// The position of every entry of the list: the sum of the lengths of the entries before it.
pub fn positions_of(all: &[Entry]) -> Vec<u64> {
    let mut positions = Vec::with_capacity(all.len());
    let mut sum = 0;
    for entry in all {
        positions.push(sum);
        sum += entry.size();
    }
    positions
}

/// “The version reads right”, for the list `all` of every entry appended so far and the cap
/// `cap`. Returns what `read_after` gave from the start.
#[track_caller]
pub fn version_reads_right(file: &[u8], all: &[Entry], cap: u64) -> Read {
    let read = read_after(file, LogPosition::START);
    let positions = positions_of(all);

    // The lines are entries of `all`, in the order of `all`, each with its position and its
    // bytes.
    let mut returned = vec![false; all.len()];
    let mut latest = None;
    for (position, line) in read.lines() {
        let index = match positions.binary_search(&position.get()) {
            Ok(index) => index,
            Err(_) => panic!("a line has the position {position}, at which no entry begins"),
        };
        assert!(
            latest.is_none_or(|latest| index > latest),
            "the entry {index} is returned behind the entry {latest:?}"
        );
        latest = Some(index);
        let mut again = Vec::new();
        LogEntry::Line(line.clone()).encode(&mut again).unwrap();
        assert!(
            again == all[index].bytes(),
            "the line at the position {position} is not the entry {index}: {}",
            shown(&again)
        );
        returned[index] = true;
    }
    let missing: Vec<usize> = (0..all.len()).filter(|index| !returned[*index]).collect();

    let notes = read.notes();
    match read.header.gap_at {
        None => {
            assert!(notes.is_empty(), "a note without `gap=`: {notes:?}");
            assert!(
                missing.is_empty(),
                "the header names no note, and the entries {missing:?} are not returned"
            );
        }
        Some(g) => {
            assert!(
                g.get() <= cap / 4,
                "the note is at {g}, behind a quarter of the cap {cap}"
            );
            assert_eq!(notes.len(), 1, "{notes:?}");
            let (position, note) = notes[0];
            assert_eq!(position, g);
            assert_eq!(read.note, Some(note));
            // The entries that are not returned: one run of neighbours whose first has the
            // position `g`, counted by the note.
            assert_eq!(missing.len() as u64, note.lines, "{note:?}");
            let (Some(first), Some(last)) = (missing.first(), missing.last()) else {
                panic!("the file has the note {note:?}, and every entry is returned");
            };
            assert_eq!(
                last - first + 1,
                missing.len(),
                "the entries that are not returned are no run of neighbours: {missing:?}"
            );
            assert_eq!(positions[*first], g.get());
            assert_eq!(size_of(&all[*first..=*last]), note.bytes, "{note:?}");
        }
    }

    assert_eq!(read.next, LogPosition::new(size_of(all)));
    read
}

/// Checks that the bytes are a whole version of a log with this cap, as case 10 asks of
/// every read, and returns the end of the log: the position to continue from that
/// `read_after` gives from the start. The bytes behind the last line feed are an entry that
/// is being written and are left out.
pub fn whole_version(file: &[u8], cap: u64) -> LogPosition {
    assert!(
        file.len() as u64 <= cap,
        "a read gave {} bytes, more than the cap {cap}",
        file.len()
    );
    let start = &file[..file.len().min(MAX_HEADER_LEN)];
    let (header, header_len) = match LogHeader::decode(start) {
        Ok(decoded) => decoded,
        Err(error) => panic!(
            "a read does not begin with a header: {error}: {}",
            shown(start)
        ),
    };
    let note_at = header
        .gap_at
        .map(|g| header_len + usize::try_from(g.get()).unwrap());

    let mut note_found = false;
    let mut offset = header_len;
    while let Some(len) = file[offset..].iter().position(|byte| *byte == b'\n') {
        let line = &file[offset..offset + len];
        match (LogEntry::decode(line), Some(offset) == note_at) {
            (Ok(LogEntry::Gap(_)), true) => note_found = true,
            (Ok(LogEntry::Line(_)), false) => {}
            (other, true) => panic!(
                "the line at the offset {offset}, where the header names a note, is no note: {other:?}: {}",
                shown(line)
            ),
            (other, false) => panic!(
                "the line at the offset {offset} is no line of output: {other:?}: {}",
                shown(line)
            ),
        }
        offset += len + 1;
    }
    assert!(
        note_at.is_none() || note_found,
        "the header names a note at the offset {note_at:?}, and no line begins there: {}",
        shown(start)
    );

    read_after(file, LogPosition::START).next
}

// Files and folders.

/// The names of the entries of a folder, sorted.
pub fn names_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// “Read through a handle”: all the bytes that the handle gives from its start. The handle
/// is one that the test opened itself.
pub fn read_through(handle: &mut File) -> Vec<u8> {
    handle.seek(SeekFrom::Start(0)).unwrap();
    let mut bytes = Vec::new();
    handle.read_to_end(&mut bytes).unwrap();
    bytes
}

/// The number of bytes of the file at this path.
pub fn len_of(path: &Path) -> u64 {
    fs::metadata(path).unwrap().len()
}

/// `dir`, `path` and `tmp` of a case, and a log that was created there with a cap.
pub struct Log {
    /// The temporary folder. It is removed when this value is dropped.
    dir: TempDir,
    /// `dir/attempt-1.log`.
    pub path: PathBuf,
    /// `dir/.attempt-1.log.tmp`.
    pub tmp: PathBuf,
    /// The log file of the product.
    pub file: LogFile,
}

impl Log {
    /// A log with this cap in a new temporary folder.
    pub fn with_cap(cap: u64) -> Log {
        let (dir, path, tmp) = folder();
        let file = match LogFile::with_cap(&path, cap) {
            Ok(file) => file,
            Err(error) => panic!("the log file was not created: {error:?}"),
        };
        Log {
            dir,
            path,
            tmp,
            file,
        }
    }

    /// A log with the cap `SMALL`.
    pub fn small() -> Log {
        Log::with_cap(SMALL)
    }

    /// `dir`.
    pub fn dir(&self) -> &Path {
        self.dir.path()
    }

    /// Appends `entry(i, 1000)` for every number, each with a call of its own; every call
    /// must be `Ok`.
    pub fn append_thousands(&mut self, numbers: std::ops::RangeInclusive<u64>) {
        for i in numbers {
            if let Err(error) = self.file.append(&entry(i, 1_000)) {
                panic!("the entry {i} was not appended: {error:?}");
            }
        }
    }

    /// The bytes of the file at `path`, read anew.
    pub fn read(&self) -> Vec<u8> {
        fs::read(&self.path).unwrap()
    }

    /// “`dir` holds only the log.”
    #[track_caller]
    pub fn holds_only_the_log(&self) {
        assert_eq!(names_in(self.dir()), ["attempt-1.log"]);
    }
}

/// A new temporary folder `dir`, with `path` and `tmp` in it. Nothing is created in it.
pub fn folder() -> (TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("attempt-1.log");
    let tmp = dir.path().join(".attempt-1.log.tmp");
    (dir, path, tmp)
}

/// A log of the product and its reference, which get the same entries, and the list of the
/// test with every entry appended so far.
pub struct Run {
    /// The log of the product.
    pub log: Log,
    /// The cap that the case names.
    pub cap: u64,
    /// The reference.
    pub reference: Reference,
    /// `all`: every entry appended so far. The test keeps it apart from the reference.
    pub all: Vec<Entry>,
}

impl Run {
    /// A log with this cap, which is within the bounds of a cap, and its reference.
    pub fn with_cap(cap: u64) -> Run {
        Run {
            log: Log::with_cap(cap),
            cap,
            reference: Reference::new(cap),
            all: Vec::new(),
        }
    }

    /// Appends these entries with one call of `append`, which must be `Ok`, and gives them
    /// to the reference one by one. Returns how many drops the reference made for them.
    pub fn append(&mut self, entries: &[Entry]) -> usize {
        if let Err(error) = self.log.file.append(&bytes_of(entries)) {
            panic!(
                "the call with the entries from {} on was not appended: {error:?}",
                self.all.len()
            );
        }
        let mut drops = 0;
        for entry in entries {
            if self.reference.push(entry.clone()) {
                drops += 1;
            }
            self.all.push(entry.clone());
        }
        drops
    }

    /// “The version is right”: the bytes of the file at `path`, read anew, equal the bytes
    /// of the reference and are at most as many as the cap, and `dir` holds only the log.
    /// Returns the bytes of the file.
    #[track_caller]
    pub fn version_is_right(&self) -> Vec<u8> {
        let file = self.log.read();
        assert_bytes(&file, &self.reference.bytes());
        assert!(
            file.len() as u64 <= self.cap,
            "the file has {} bytes, more than the cap {}",
            file.len(),
            self.cap
        );
        self.log.holds_only_the_log();
        file
    }

    /// “The version reads right”, for these bytes of the file.
    #[track_caller]
    pub fn version_reads_right(&self, file: &[u8]) -> Read {
        version_reads_right(file, &self.all, self.cap)
    }
}

// Generated inputs.

/// The generator of the generated cases: xorshift on 64 bits, started with the seed that the
/// case names. Only its three shifts are those of the generator of 121: a number below `n`
/// is the whole draw modulo `n` here (design review 1, F3).
pub struct Xorshift(u64);

impl Xorshift {
    pub fn new(seed: u64) -> Xorshift {
        assert_ne!(seed, 0, "xorshift stays at 0 for ever");
        Xorshift(seed)
    }

    /// The next draw.
    fn draw(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// The next draw modulo `n`.
    fn below(&mut self, n: u64) -> usize {
        usize::try_from(self.draw() % n).unwrap()
    }

    /// The length of the next generated entry: `d` is the next draw modulo 100; for `d`
    /// below 60 the length is 30 plus the next draw modulo 200; for `d` below 90, 30 plus
    /// the next draw modulo 4 000; for `d` below 97, 16 414 minus the next draw modulo 40;
    /// otherwise it is 30, and no second number is drawn.
    pub fn entry_len(&mut self) -> usize {
        let d = self.below(100);
        if d < 60 {
            30 + self.below(200)
        } else if d < 90 {
            30 + self.below(4_000)
        } else if d < 97 {
            LONGEST - self.below(40)
        } else {
            30
        }
    }

    /// The generated entry with the number `i`: `entry(i, n)` with the next generated
    /// length.
    pub fn entry(&mut self, i: u64) -> Entry {
        Entry::Numbered {
            i,
            n: self.entry_len(),
        }
    }
}
