//! Helpers shared by the test modules of this target: the commands and the conventions of
//! `test-cases.md` (“Conventions of cases 30 to 36”, “The commands”).
//!
//! Nothing here sends a signal, builds a `ProcessRef` or looks at a process. The gates of the
//! commands are files: a test waits for a state of the log with `wait_for`, and lets a
//! command go on by writing a file.
//!
//! [`Reference`] and [`read_after`] are those of the conventions of cases 1 to 22, written
//! anew here: this target includes nothing of another target.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use pero_acceptance::{STEP_PATH, Sandbox, launcher, t0, wait_for, wait_wrapper};
use pero_contracts::state::{StateFile, StepKey, StepResult};
use pero_contracts::step_log::{
    LogEntry, LogGap, LogHeader, LogMap, LogPosition, LogStream, MAX_GAP_LEN, MAX_HEADER_LEN,
    encode_line,
};
use pero_contracts::{Duration, RunId, StepId, Timestamp};
use pero_wrapper::{Launcher, StartedStep, StepStart};

// The commands of `test-cases.md`, byte for byte. Each ends by itself within 30 seconds, also
// when the wrapper reads nothing: none writes more to one stream than an empty pipe takes
// without a reader, unless the test has seen everything written before in the log (XC5).
// None signals anything, and none leaves a process behind.

/// One line to each stream. Writes 6 bytes to a stream. Ends at once.
pub const BOTH: &str = "echo hello; echo oops >&2";

/// One line to standard output. Writes 6 bytes. Ends at once.
pub const HELLO: &str = "echo hello";

/// Writes a file and nothing to its output. Ends at once.
pub const RAN: &str = "echo ran > ran.txt";

/// The command of the same name of 121, word for word. 16 rounds of 200 lines: the rounds 0
/// to 7 to standard error and the rounds 8 to 15 to standard output. A round has at most
/// 11 490 bytes, and after every round the command waits for the file `go-<round>.txt`. All
/// its gates share one budget of 200 rounds of a tenth of a second: a command whose file
/// does not come within that budget, 23 s, writes nothing more and leaves with the code 9.
/// About 2 s when the test answers.
pub const BIG: &str = r#"n=0; r=0; while [ $r -lt 16 ]; do i=0; while [ $i -lt 200 ]; do if [ $r -lt 8 ]; then echo "e $r $i ................................................" >&2; else echo "o $r $i ................................................"; fi; i=$((i+1)); done; while [ ! -f go-$r.txt ] && [ $n -lt 200 ]; do sleep 0.1; n=$((n+1)); done; if [ ! -f go-$r.txt ]; then exit 9; fi; r=$((r+1)); done"#;

/// Five rounds of 200 lines, 11 290 bytes each: the rounds 0 to 3 to standard error, each
/// followed by a wait for the file `go-<round>.txt`, and round 4 to standard output without
/// a wait; then it writes `finished` to `done.txt` and ends with 0. All its gates share one
/// budget of 200 rounds of a tenth of a second: a command whose file does not come within
/// that budget, 24 s as measured, writes nothing more and leaves with the code 9. About 1 s
/// when the test answers.
pub const GIVEUP: &str = r#"n=0; r=0; while [ $r -lt 5 ]; do i=0; while [ $i -lt 200 ]; do if [ $r -lt 4 ]; then echo "e $r $i ................................................" >&2; else echo "o $r $i ................................................"; fi; i=$((i+1)); done; if [ $r -lt 4 ]; then while [ ! -f go-$r.txt ] && [ $n -lt 200 ]; do sleep 0.1; n=$((n+1)); done; if [ ! -f go-$r.txt ]; then exit 9; fi; fi; r=$((r+1)); done; echo finished > done.txt"#;

/// The header of a log file without a note: the 11 bytes `pero-log 1` and a line feed.
pub const HEADER: &[u8] = b"pero-log 1\n";

/// The cap of the cases with a cap: 65 536, the smallest.
pub const CAP: u64 = 65_536;

/// T0 and this many seconds.
pub fn t0_plus(seconds: u64) -> Timestamp {
    t0().checked_add(Duration::from_secs(seconds)).unwrap()
}

/// The path as text; the sandbox keeps its paths valid UTF-8.
pub fn text_of(path: &Path) -> &str {
    match path.to_str() {
        Some(text) => text,
        None => panic!("the path {} is not valid UTF-8", path.display()),
    }
}

/// All the bytes of a file.
pub fn read_bytes(path: &Path) -> Vec<u8> {
    match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("cannot read {}: {error}", path.display()),
    }
}

/// Creates one folder.
pub fn create_folder(path: &Path) {
    if let Err(error) = std::fs::create_dir(path) {
        panic!("cannot create the folder {}: {error}", path.display());
    }
}

/// The names of the entries of a folder, sorted.
pub fn names_in(folder: &Path) -> Vec<String> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => panic!("cannot list the folder {}: {error}", folder.display()),
    };
    let mut names: Vec<String> = entries
        .map(|entry| match entry {
            Ok(entry) => entry.file_name().to_string_lossy().into_owned(),
            Err(error) => panic!("cannot list the folder {}: {error}", folder.display()),
        })
        .collect();
    names.sort();
    names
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

// The lines of a command.

/// One line of output as an entry: what `encode_line` appends, not continued.
pub fn entry(at: Timestamp, stream: LogStream, text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    encode_line(&mut out, at, stream, false, text).unwrap();
    out
}

/// The 200 lines of one round as entries, with the time of the round, T0 + r s: for the
/// line i the text is `e` or `o`, the number of the round, the number of the line and 48
/// dots, with one space between them.
fn round_on(r: u64, stream: LogStream) -> Vec<Vec<u8>> {
    let letter = match stream {
        LogStream::Err => 'e',
        LogStream::Out => 'o',
    };
    let dots = ".".repeat(48);
    (0..200)
        .map(|i| entry(t0_plus(r), stream, &format!("{letter} {r} {i} {dots}")))
        .collect()
}

/// `round(r)` of BIG: the rounds 0 to 7 go to standard error, the rounds 8 to 15 to standard
/// output.
pub fn big_round(r: u64) -> Vec<Vec<u8>> {
    assert!(r < 16, "BIG has the rounds 0 to 15");
    round_on(
        r,
        if r < 8 {
            LogStream::Err
        } else {
            LogStream::Out
        },
    )
}

/// `round(r)` of GIVEUP: the rounds 0 to 3 go to standard error, round 4 to standard output.
pub fn giveup_round(r: u64) -> Vec<Vec<u8>> {
    assert!(r < 5, "GIVEUP has the rounds 0 to 4");
    round_on(
        r,
        if r < 4 {
            LogStream::Err
        } else {
            LogStream::Out
        },
    )
}

/// The sum of the bytes of these entries.
pub fn size_of(entries: &[Vec<u8>]) -> u64 {
    entries.iter().map(|entry| entry.len() as u64).sum()
}

// The reference.

/// What the reference keeps of the drops, once one was made.
#[derive(Debug, Clone, Copy)]
struct Cut {
    /// The number of entries of the head: `h` of CF4.
    head: usize,
    /// The index of the first entry of the tail: `t` of CF4, counted from 0.
    tail_from: usize,
    /// The time of the note: the time of the entry that caused the latest drop.
    at: Timestamp,
}

/// The reference: the file of CF2 to CF4 for the entries it was given, as a list. It is
/// written from the specification in the plainest way and does not look at the product.
#[derive(Debug)]
pub struct Reference {
    /// `C`.
    cap: u64,
    /// Every entry that was appended, in order.
    all: Vec<Vec<u8>>,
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

    /// The reference of a log with this cap to which these entries were appended, in order.
    pub fn of(cap: u64, entries: &[Vec<u8>]) -> Reference {
        let mut reference = Reference::new(cap);
        for entry in entries {
            reference.push(entry.clone());
        }
        reference
    }

    /// The header of the file, and its note when there is one.
    fn header_and_note(&self) -> (Vec<u8>, Vec<u8>) {
        let mut header = Vec::new();
        let mut note = Vec::new();
        match self.cut {
            None => LogHeader { gap_at: None }.encode(&mut header),
            Some(cut) => {
                let dropped = &self.all[cut.head..cut.tail_from];
                LogHeader {
                    gap_at: Some(LogPosition::new(size_of(&self.all[..cut.head]))),
                }
                .encode(&mut header);
                LogEntry::Gap(LogGap {
                    at: cut.at,
                    bytes: size_of(dropped),
                    lines: dropped.len() as u64,
                })
                .encode(&mut note)
                .unwrap();
            }
        }
        (header, note)
    }

    /// The numbers of the entries of the head and of the first entry behind the note. A file
    /// without a note is all head.
    fn head_and_tail_from(&self) -> (usize, usize) {
        match self.cut {
            None => (self.all.len(), self.all.len()),
            Some(cut) => (cut.head, cut.tail_from),
        }
    }

    /// The bytes of the file, built from the list.
    pub fn bytes(&self) -> Vec<u8> {
        let (header, note) = self.header_and_note();
        let (head, tail_from) = self.head_and_tail_from();
        [
            header,
            self.all[..head].concat(),
            note,
            self.all[tail_from..].concat(),
        ]
        .concat()
    }

    /// One more entry is appended. Returns whether it caused a drop.
    pub fn push(&mut self, entry: Vec<u8>) -> bool {
        let quarter = self.cap / 4;
        let file = self.bytes();

        // CF3: an entry that fits is appended.
        if (file.len() + entry.len()) as u64 <= self.cap {
            self.all.push(entry);
            return false;
        }

        // CF4: an entry that does not fit causes a drop.
        // The head: the longest run of the first entries that has at most `Q` bytes.
        let mut head = 0;
        while head < self.all.len() && size_of(&self.all[..=head]) <= quarter {
            head += 1;
        }
        // The tail: from the first entry that the file holds behind its head and that begins
        // in the file at an offset of `C − Q` or more. When there is none, the tail is empty.
        // The walk is over the entries that the file holds, with their offsets in it.
        let (header, note) = self.header_and_note();
        let (old_head, old_tail_from) = self.head_and_tail_from();
        let mut tail_from = self.all.len();
        let mut offset = header.len() as u64;
        for (index, held) in self.all.iter().enumerate() {
            if index == old_tail_from {
                offset += note.len() as u64;
            }
            if index >= old_head && index < old_tail_from {
                // Dropped before: the file does not hold it.
                continue;
            }
            if index >= head && offset >= self.cap - quarter {
                tail_from = index;
                break;
            }
            offset += held.len() as u64;
        }

        // The time of the note is the time of the entry that caused the drop (CE2).
        let at = match LogEntry::decode(&entry[..entry.len() - 1]) {
            Ok(LogEntry::Line(line)) => line.at,
            other => panic!(
                "the reference was given an entry that is no line of output: {other:?}: {}",
                shown(&entry)
            ),
        };
        self.cut = Some(Cut {
            head,
            tail_from,
            at,
        });
        self.drops += 1;
        self.all.push(entry);
        true
    }

    /// How many drops were made.
    pub fn drops(&self) -> usize {
        self.drops
    }
}

// Reading a file as a reader does.

/// What `read_after` returns.
#[derive(Debug)]
pub struct Read {
    /// The header of the file.
    pub header: LogHeader,
    /// The entries after the position that was given, each with its position.
    pub entries: Vec<(LogPosition, LogEntry)>,
    /// The position to continue from.
    pub next: LogPosition,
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
    let map = match header.gap_at {
        None => LogMap::without_gap(header_len),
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
                Ok(LogEntry::Gap(note)) => LogMap::with_gap(header_len, at, &note),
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
        entries,
        next: map.position_of(offset as u64),
    }
}

/// The check of “a look at the log”: the bytes are a whole version of a log with the cap
/// 65 536. Returns the end of the log, the position to continue from that `read_after` gives
/// from the start. Bytes behind the last line feed are an entry that is being written and
/// are left out.
pub fn whole_version(file: &[u8]) -> LogPosition {
    assert!(
        file.len() as u64 <= CAP,
        "a look at the log found {} bytes, more than the cap {CAP}",
        file.len()
    );
    let start = &file[..file.len().min(MAX_HEADER_LEN)];
    let (header, header_len) = match LogHeader::decode(start) {
        Ok(decoded) => decoded,
        Err(error) => panic!(
            "a look at the log found no header: {error}: {}",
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

// A case.

/// The run id of every step.
pub fn run_id() -> RunId {
    RunId::new(t0(), 7)
}

/// The step key of every step.
pub fn step_key() -> StepKey {
    StepKey::Step(StepId::new("s").unwrap())
}

/// The start of a case: a sandbox, its launcher, and the folders `work` and `attempt` below
/// the apps root, both created. The result file is `attempt/attempt-1.result.json`, the log
/// file is `attempt/attempt-1.log`, and `tmp` is `attempt/.attempt-1.log.tmp`.
pub struct Case {
    pub sb: Sandbox,
    launcher: Launcher,
    pub work: PathBuf,
    pub attempt: PathBuf,
    pub result_file: PathBuf,
    pub log_file: PathBuf,
    pub tmp: PathBuf,
    /// The end of the log at the look before this one.
    end_before: Cell<LogPosition>,
}

impl Case {
    pub fn new() -> Case {
        let sb = Sandbox::new();
        let launcher = launcher(&sb);
        let work = sb.apps_root().join("work");
        let attempt = sb.apps_root().join("attempt");
        create_folder(&work);
        create_folder(&attempt);
        Case {
            result_file: attempt.join("attempt-1.result.json"),
            log_file: attempt.join("attempt-1.log"),
            tmp: attempt.join(".attempt-1.log.tmp"),
            sb,
            launcher,
            work,
            attempt,
            end_before: Cell::new(LogPosition::START),
        }
    }

    /// The step of this command built without `.log_file`.
    pub fn step_without_log(&self, command: &str) -> StepStart {
        StepStart::new(
            run_id(),
            step_key(),
            1,
            command,
            text_of(&self.work),
            text_of(&self.result_file),
        )
        .env(BTreeMap::from([("PATH".to_owned(), STEP_PATH.to_owned())]))
    }

    /// “The step of COMMAND”: a case adds `.log_cap(…)` where it names it.
    pub fn step(&self, command: &str) -> StepStart {
        self.step_without_log(command)
            .log_file(text_of(&self.log_file))
    }

    /// “Start”: `launcher.start(step).await`, which must be `Ok`.
    pub async fn start(&self, step: StepStart) -> StartedStep {
        match self.launcher.start(step).await {
            Ok(started) => started,
            Err(error) => panic!("the launcher did not start the step: {error:?}"),
        }
    }

    /// “Write `go-<r>.txt`”: puts an empty file of this name into the working directory of
    /// the command.
    pub fn write_go(&self, r: u64) {
        let path = self.work.join(format!("go-{r}.txt"));
        if let Err(error) = std::fs::write(&path, b"") {
            panic!("cannot write {}: {error}", path.display());
        }
    }

    /// “Set the clock to T0 + n s.”
    pub fn set_clock(&self, seconds: u64) {
        self.sb.clock().set(t0_plus(seconds));
    }

    /// “The result”: waits until the result file exists and reads it. The wrapper writes the
    /// file through a temporary file and a rename, so a file that exists is whole. Checks the
    /// format, the run id, the step, the attempt 1 and `started_at == T0`.
    pub fn result(&self) -> StepResult {
        let what = format!("the result file {}", self.result_file.display());
        wait_for(&what, || self.result_file.exists().then_some(()));
        let bytes = read_bytes(&self.result_file);
        let result = match StepResult::from_json(&bytes) {
            Ok(result) => result,
            Err(error) => panic!(
                "the result file holds no step result: {error:?}: {:?}",
                String::from_utf8_lossy(&bytes)
            ),
        };
        assert_eq!(result.format, StepResult::FORMAT, "{result:?}");
        assert_eq!(result.run_id, run_id(), "{result:?}");
        assert_eq!(result.step, step_key(), "{result:?}");
        assert_eq!(result.attempt, 1, "{result:?}");
        assert_eq!(result.started_at, t0(), "{result:?}");
        result
    }

    /// The text of the result file, which must exist.
    pub fn result_text(&self) -> String {
        String::from_utf8_lossy(&read_bytes(&self.result_file)).into_owned()
    }

    /// “The final log”: the bytes of the log file after the wrapper has ended.
    pub fn final_log(&self) -> Vec<u8> {
        read_bytes(&self.log_file)
    }

    /// “A look at the log”: reads the bytes of the log file anew and checks that they are a
    /// whole version. Returns the end of the log at this look, or `None` while the log file
    /// does not exist yet: the wrapper creates it only after its listeners are installed
    /// (121 G6). An end below the end of the look before it fails the case at once.
    fn look(&self) -> Option<LogPosition> {
        let bytes = match std::fs::read(&self.log_file) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return None,
            Err(error) => panic!("cannot read {}: {error}", self.log_file.display()),
        };
        let end = whole_version(&bytes);
        let before = self.end_before.get();
        assert!(
            end >= before,
            "the end of the log is {end} at a look, and it was {before} at the look before it"
        );
        self.end_before.set(end);
        Some(end)
    }

    /// “Wait until the end of the log is p”: `wait_for` with looks at the log. The wait ends
    /// at a look whose end of the log is `p`. A look whose end is above `p`, or below the
    /// end of the look before it, fails the case at once.
    pub fn wait_until_end_is(&self, p: u64) {
        let p = LogPosition::new(p);
        let what = format!("the end {p} of the log file {}", self.log_file.display());
        wait_for(&what, || {
            let end = self.look()?;
            assert!(
                end <= p,
                "the end of the log is {end} at a look, above the {p} that the test waits for"
            );
            (end == p).then_some(())
        });
    }

    /// Case 31: `wait_for` until the bytes of the log file are `expected`. A look that finds
    /// bytes that are not a beginning of `expected` fails the case at once. The log file
    /// exists when this is called.
    pub fn wait_until_log_is(&self, expected: &[u8]) {
        let what = format!(
            "the {} bytes of the log file {} at which the log was given up",
            expected.len(),
            self.log_file.display()
        );
        wait_for(&what, || {
            let bytes = read_bytes(&self.log_file);
            if !expected.starts_with(&bytes) {
                // The message of this comparison shows where the two differ.
                assert_bytes(&bytes, expected);
            }
            (bytes == expected).then_some(())
        });
    }
}

/// “The wrapper ends with 0”: `wait_wrapper` gives a status with the code 0.
pub async fn wrapper_ends_with_0(started: StartedStep) {
    let status = wait_wrapper(started).await;
    assert_eq!(status.code(), Some(0), "{status:?}");
}
