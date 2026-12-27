# 015-contracts-log: specification

Design pass 1, iteration 2. What changed after design review 1 is listed in `notes.md`, under “Design, iteration 2”.

## 1. Scope

Board line: “The format of a step log line, needed by the wrapper that writes logs and the state store that reads them.”

This task adds to `pero-contracts`, in a new folder `src/step_log/`, the format of a step log file: its header, an entry (a line of output with its timestamp and its stream marker, or the note that stands for a dropped middle), the position in a log, and the functions that turn one entry into the bytes of one line and back. The functions work on bytes in memory; the module opens no file.

It settles the three points that the proposal in the 012 specification left open: where the code lives (decision L1), whether 013 depends on this task (L2), and which task defines a position in a log (L3).

Who uses it:

| Task | Uses |
| --- | --- |
| 121-wrapper-logs | Writes the file: `LogHeader::encode`, `encode_line`, and `LogEntry::encode` for the note |
| 112-state-logs | Reads the file: `LogHeader::decode`, `LogEntry::decode`, `LogMap`, `LogPosition` |
| 013-contracts-api | Carries `LogEntry` and `LogPosition` in the requests and answers of the log commands |

Out of scope:

- Capturing the output of a command, cutting it into lines, masking secrets, the size cap and the moment the middle is dropped: 121. This specification fixes only what a reader of a file relies on: the rules of a whole file (F6), among them that masking comes before cutting, and how a file changes over time (F7).
- Opening and reading a log file, the tail, the search, following, the limits of one answer: 112.
- The requests and answers of the log commands: 013. The commands themselves and what they print: 151 to 153. The log page: 161.
- The name of a log file, its place in the step folder and how the files of two attempts are told apart. This specification names no file and no folder.
- The value of the size cap and the retention of logs: the configuration tasks and 230.
- The daemon’s own log, which goes to standard error through the `log` crate. It has nothing to do with this format.
- Everything of the later waves. Section 10 says how the format takes them.

## 2. Decisions

A decision that the concept does not cover is an assumption: it has a number from section 11 and an entry in `docs/open-questions.md`. Every behaviour this specification states was checked against a throwaway implementation of the whole interface, on the pinned toolchain.

| # | Decision | Choice and reason | Follows from |
| --- | --- | --- | --- |
| L1 | Where the code lives | A new module of `pero-contracts`, `step_log`, in the folder `src/step_log/`, reached as `pero_contracts::step_log::<Name>`. One line in `src/lib.rs` declares it (section 3). The format is used by three parts: the wrapper writes it, the state store reads it, the API types carry it. It is not a state document of 012: those are JSON documents read whole through `StateFile`, and a log is text that is appended to and read in pieces. It is not an API type either: the wrapper and the state store must not need the API types. Under `src/state/` this task would also wait for 012 and two tasks would own one folder. Rules K1 to K4 of the 010 specification give folders to 011, 012 and 013 only, so a fourth area needs one line in the base file `src/lib.rs`; this contracts task makes that one edit, and neither 011 nor 012 touches that file, so the branches merge without a conflict. The name is `step_log` and not `log`: the daemon’s own log goes through the crate `log`, and a module of that name would be mistaken for it wherever both are in scope | Task 010 specification, section 4 (K1 to K4); `CLAUDE.md` “Technical decisions”, “Output and log”. Assumption A1 |
| L2 | Does 013 depend on this task | Yes. The answers of the log commands carry entries with their parts, as `LogEntry`, and the position as `LogPosition`; 013 uses these types and defines none of its own for them. If an answer carried the lines of the file as text, every client would cut the prefix off itself and the line format would become part of the API, which the concept rules out: “Only the daemon knows the file layout, so file formats can change without breaking clients”. An agent and the dashboard need the stream and the time as values, to filter the errors and to show the time, and the note about a dropped middle as numbers. With the parts in the answer, one definition serves the file and the API; two would have to be kept equal by hand | Concept “API and MCP”, “Investigation commands”. Assumption A9 |
| L3 | Which task defines a position in a log | This one. A position (`LogPosition`) is the number of bytes of all lines of output written to the log before that point, each with its prefix and its line feed, whether or not they are still in the file. 013 carries it, 112 turns it into an offset in the file with `LogMap`, 121 keeps it true when it drops the middle. A position must mean the same to the part that writes the file and the part that reads it: a plain offset in the file would point somewhere else after the wrapper drops the middle, while a client still holds it. So the definition belongs with the format. It costs nothing in the file: no counter is stored per line, and the position of an entry follows from its offset and at most one number, the size of the dropped middle | Concept “Investigation commands” (“A request returns the lines after a given position”), “Logs” (the middle is dropped). Assumption A8 |
| L4 | Text, not JSON | A step log is a text file in UTF-8 with one entry per line. It is not JSON Lines. The wrapper writes an entry for every line of output of every step, and the daemon reads logs from the end and searches them. A text line with a fixed prefix is written with one copy of the text and no escaping, and is searched as bytes. A person or an agent may read a run folder directly, and such a file works with `tail` and `grep`. `CLAUDE.md` names JSON for state files, API bodies and the files handed to steps; a log is none of the three: the concept lists logs next to the state files of a step folder, not among them | Concept “Logs”, “Run folder”, “API and MCP” (“Reading run folders directly is fine”), “Goal” (lightness budget); `CLAUDE.md` “Technical decisions”, “Serialization”. Assumption A2 |
| L5 | The prefix of a line | 29 bytes, always: the time with milliseconds (24), a space, a marker of three letters (`out`, `err`, or `gap` for the note), and one separator byte. A reader finds the text of a line without parsing anything, and lines of the two streams line up in a terminal. There is no marker for lines of the wrapper itself: the concept names two streams | Concept “Logs” (“Every line has a timestamp and a stream marker: output or error”); `CLAUDE.md` “Technical decisions”, “Time” (the text form of a moment). Assumption A4 |
| L6 | Format version | The first line of the file is a header, `pero-log 1`. A log is not JSON, so the version cannot be a member named `format`; it is the first thing in the file, and the reader checks it before anything else, as 012 does for state files. The line also tells someone who opens the file what it is | Concept “Workflow definition” (“Workflow YAML and state files carry a format version number, so a newer daemon can read older files”). Assumption A3 |
| L7 | The text of a line | Kept as it is, with no escaping. It is valid UTF-8 and holds no line feed; everything else stays: a carriage return, tabs, the escape sequences of a terminal, spaces at both ends. The line feed is the only byte that the framing needs | Lightness budget. Assumption A6 |
| L8 | The longest entry | The text of one entry has at most 16 384 bytes. A longer line of output is written as several entries, and every entry after the first carries `+` in place of the space after the marker. A bound on one entry bounds the memory of the wrapper and of every reader. Of a line that does not end, the wrapper holds one entry at most and, in front of the cut, the bytes that the mask still holds back (F6.8): fewer than the longest secret value has, and the wrapper holds the secret values themselves anyway. For a reader, the start of an entry is at most `MAX_LINE_LEN` bytes before its line feed, so reading from the end or from the middle needs one small buffer. A command that prints 50 MB without a line feed must not make the wrapper or the daemon hold 50 MB | `CLAUDE.md` “Design rules” (lightness budget); concept “Logs” (logs get large). Assumption A5 |
| L9 | The dropped middle | One note in the file, at the place of the dropped entries, written as an entry with the marker `gap` and two numbers: how many bytes and how many entries were dropped, in total since the log began. The header of such a file names the position of the note. The note stands where the gap is, so whoever reads the file sees it in place. The header points at it, so a reader that starts at the end or at a position finds it with one small read and never scans the file. There is one note and it is cumulative: when more is dropped later, the note grows, and a reader has one number to take into account | Concept “Logs” (“the head and the tail are kept and the middle is dropped, with a note of how much was skipped”). Assumption A7 |
| L10 | A position in JSON | A string of digits, not a number. For a client it is a token to send back, not a number to compute with; as a string, no reader of JSON rounds it (a JavaScript number holds 53 bits) | `CLAUDE.md` “Technical decisions”, “Contracts” (a base type, not a bare number). Assumption A8 |
| L11 | An entry that is being written | Bytes after the last line feed of a file are not part of the log. The wrapper appends while the daemon reads, and there are no locks; an entry exists once its line feed is in the file | `CLAUDE.md` “Design rules” (one writer, no locks). Assumption A10 |
| L12 | Plain data | `LogLine`, `LogGap` and `LogEntry` have public fields, a JSON form and a schema. `encode` refuses what a file cannot hold; reading an entry from JSON checks only the types of the members. The same convention as decision S6 of 012 | `CLAUDE.md` “Technical decisions”, “Contracts”, “JSON Schema” |
| L13 | Functions | Each works on one line or one header in memory: bytes in, a value out, and writing appends to a `Vec<u8>` that the caller owns. Nothing here opens, reads or writes a file, and nothing reads a clock | `CLAUDE.md` “Technical decisions”, “Contracts” (no input or output), “Clock” |
| L14 | Positions and offsets | The arithmetic between a position and an offset in a file is one small type, `LogMap`. The reader in 112 and every test need the same cases; written once, next to the definition of a position, they cannot drift from it | L3 |
| L15 | Errors | Four enums, one per kind of input. An error of writing holds numbers only and never the text. An error of reading holds a short start of the line. The text given to `encode_line` is masked already, but an error that copied it would be one more place for a secret if a caller ever got the order wrong; a line read from a log file was masked before it was written | `CLAUDE.md` “Technical decisions”, “Errors”; “Design rules” (secret values never appear in logs) |
| L16 | Times | The time of a line is when the wrapper read it from the command; the time of a note is when the wrapper wrote the note. The times in a file are not sorted, and nothing here sorts them | Concept “Logs” (“Order is preserved within each stream; between the two streams it is approximate”). Assumption A11 |
| L17 | Dependencies | No new crate, and the manifest of `pero-contracts` is not touched (section 8) | `CLAUDE.md` “Technical decisions”, “Dependencies” |
| L18 | How a file changes over time | A file grows by appended entries, and when the middle is dropped a new file takes its place through a rename. No byte that is in a file is ever changed or removed in place (F7). The reading of section 5.9 is right for one version of a file, in which the header, the note and the offsets agree. A writer that changed a file in place could keep every rule of a file at rest and still give a reader that works at that moment wrong entries under wrong positions, with no error. So how a file changes is part of the contract, and so is the reader’s part, one handle per request (F8). The concept’s rule for state files, every write through a temporary file and a rename, is not applied to an append: a file of up to the cap cannot be written again for every line of output. The drop of the middle does follow it | Concept “State files” (one writer, no locks, a temporary file and a rename), “Logs” (the cap), “Investigation commands” (following a log); `CLAUDE.md` “Design rules”. Assumption A13 |
| L19 | Masking and the cut | Masking comes first: the writer masks the output of each stream as one run of bytes and only then cuts it into lines and into entries (F6.8). The entry limit of L8 puts a border inside a line that the concept does not have. A mask that looked at one entry at a time would find neither part of a secret that lies across that border, and every client that joins the entries of a line would print the secret whole. Masking itself stays with 121. The contract fixes its place in the order and what that costs: the wrapper holds back fewer bytes than the longest secret value has, so its memory stays bounded | Concept “Logs” (“Secrets are masked in the wrapper, because every line passes through it”), “Secrets” (“Values are masked in logs”); `CLAUDE.md` “Design rules” (secret values never appear in logs). Assumption A14 |

## 3. Changes outside the folder

One file, `crates/pero-contracts/src/lib.rs`. Exactly four lines are added, and no line is removed or changed.

After the last line of the list of rules in the crate documentation (the line that ends with “and changes nothing else.”), three lines:

```rust
//!
//! The module [`step_log`], the format of a step log file, was added by 015-contracts-log and
//! belongs to it. It is reached by path as well, and nothing of it is re-exported here.
```

In the list of modules, between `pub mod state;` and `pub mod time;`, one line:

```rust
pub mod step_log;
```

Rule K4 of the 010 specification fixed the module list of this file, and its section 4 says that later contract tasks do not edit it. This task is the exception, because it adds an area that 010 did not foresee (decision L1, assumption A1). Tasks 011, 012 and 013 do not change `src/lib.rs`, so the edit meets no other.

Not changed: the other base files of the crate, `crates/pero-contracts/Cargo.toml`, the root `Cargo.toml`, `Cargo.lock` and `tests/acceptance/Cargo.toml`. The module needs `serde`, `schemars` and `thiserror`, which the crate already depends on. It does not need `serde_json` outside tests, so the one manifest edit that 011 and 012 make is not made here, and no feature of any dependency is turned on. When main already has that edit, this task does not take it back either (section 8).

## 4. Layout and ownership

Task 015 owns `crates/pero-contracts/src/step_log/**`.

- `src/step_log/mod.rs` gets the module documentation, which describes the file format of section 5.1 and gives the rules for the writer and the reader of a file (statement X3), the submodules and the re-exports. How the code is split into files inside the folder is the developer’s choice; submodules are private.
- Every public name of section 5 is reached as `pero_contracts::step_log::<Name>`, for example `pero_contracts::step_log::LogEntry`. Nothing is re-exported from the crate root.
- The module uses the base types of the crate root (`Timestamp`, `FormatVersion`, `FormatVersionError`) and nothing from `workflow`, `state` or `api`.
- After this task the rules K1 to K3 of the 010 specification hold for the folder as they do for the other three: a later change of the format is a contracts task that works inside `src/step_log/`.

## 5. Interface

Everything below is public and lives in `pero_contracts::step_log`.

Derives:

- `LogStream`: `Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, schemars::JsonSchema`.
- `LogPosition`: `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default`. It implements `Display`, `FromStr`, `Serialize`, `Deserialize` and `JsonSchema` by hand.
- `LogLine` and `LogEntry`: `Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema`. `LogGap`: the same and `Copy`.
- `LogHeader`: `Debug, Clone, Copy, PartialEq, Eq, Default`. `LogMap`: `Debug, Clone, Copy, PartialEq, Eq`. Neither has a JSON form: they describe a file and never leave the daemon.
- The four error enums: `Debug, Clone, PartialEq, Eq, thiserror::Error`. They are not `#[non_exhaustive]`.

The comments in the code blocks are the meaning of the members. The developer keeps them as documentation comments.

### 5.1 The file

A step log is a text file in UTF-8. Every line ends with one line feed (the byte `0A`) and never with a carriage return and a line feed; the file has no byte order mark. `SP` is one space.

```text
file     = header *line [ note *line ] [ fragment ]

header   = "pero-log " version [ " gap=" number ] LF
line     = time SP stream sep text LF
note     = time SP "gap" SP "bytes=" count " lines=" count LF

version  = "1"
time     = 4DIGIT "-" 2DIGIT "-" 2DIGIT "T" 2DIGIT ":" 2DIGIT ":" 2DIGIT "." 3DIGIT "Z"
stream   = "out" / "err"
sep      = SP / "+"
text     = 0 to 16384 bytes of UTF-8 without LF
number   = "0", or 1 to 20 digits that do not start with "0", at most 18446744073709551615
count    = number, at least 1
fragment = bytes without LF: an entry that is being written
```

The lines after the header are the entries. An entry is a `line`, one line of output, or the `note`, which stands for the dropped middle. Every entry has the same layout:

| Bytes | Hold |
| --- | --- |
| 0 to 23 | The time, as `Timestamp` writes it: always 24 bytes, always with milliseconds |
| 24 | A space |
| 25 to 27 | The marker: `out` for standard output, `err` for standard error, `gap` for the note |
| 28 | A space. For `out` and `err` it is `+` when the entry continues the latest entry of the same stream before it |
| 29 and on | For `out` and `err`: the text of the line, as it is. For `gap`: `bytes=N lines=M` |
| The last | A line feed |

The position of a point in a log is the number of bytes of all lines of output written to the log before that point, each counted with its prefix and its line feed, whether or not they are still in the file. The header and the note are not counted. So the first entry of every log has the position 0, an entry of `n` bytes at the position `p` is followed by the position `p + n`, and dropping the middle changes no position. The note stands at the position of the first dropped entry, which the header names after `gap=`, and the entry after the note has that position plus the `bytes` of the note. The end of a log is the position after its last complete entry.

The rules of a whole file are statements F1 to F6 of section 6. F7 says how a file changes over time, and F8 what a reader may rely on while it does. The grammar describes a file that has its header; F7.1 says what a file is before that. Section 7 shows four files byte for byte.

### 5.2 Constants

```rust
/// The newest format version of a step log, and the one that this version of Pero writes.
pub const LOG_FORMAT: FormatVersion = FormatVersion::V1;

/// The number of bytes of an entry before its text: the time (24), a space, the marker (3)
/// and the separator.
pub const LINE_PREFIX_LEN: usize = 29;

/// The longest text of one entry, in bytes.
pub const MAX_TEXT_LEN: usize = 16_384;

/// The longest entry, in bytes, without its line feed: `LINE_PREFIX_LEN + MAX_TEXT_LEN`.
/// The start of an entry is at most this many bytes before its line feed.
pub const MAX_LINE_LEN: usize = 16_413;

/// The longest header, in bytes, with its line feed. A reader gives this many bytes of the
/// start of a file to `LogHeader::decode`, or the whole file when it is shorter.
pub const MAX_HEADER_LEN: usize = 36;

/// The longest note, in bytes, with its line feed.
pub const MAX_GAP_LEN: usize = 83;
```

### 5.3 Stream

```rust
/// Which output of the command a line came from.
#[serde(rename_all = "snake_case")]
pub enum LogStream {
    /// Standard output. The text is `out`.
    Out,
    /// Standard error. The text is `err`.
    Err,
}

impl LogStream {
    /// The marker in a log file, which is also the text in JSON.
    pub const fn as_str(self) -> &'static str;
}

impl std::fmt::Display for LogStream { /* the text of `as_str` */ }
```

### 5.4 Position

```rust
/// A position in the log of one attempt (section 5.1). Positions of different logs have
/// nothing to do with each other.
pub struct LogPosition(/* private: the number of bytes, a u64 */);

impl LogPosition {
    /// The position of the first entry of every log: 0.
    pub const START: LogPosition;

    pub const fn new(bytes: u64) -> LogPosition;

    /// The number of bytes.
    pub const fn get(self) -> u64;
}

impl std::fmt::Display for LogPosition { /* the number in decimal */ }

impl std::str::FromStr for LogPosition {
    type Err = LogPositionError;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LogPositionError {
    /// `value` is the whole text that was given.
    #[error(
        "log position {value:?} is malformed: expected a whole number from 0 to 18446744073709551615, without sign and without leading zeros"
    )]
    Malformed { value: String },
}
```

`LogPosition::default()` is `LogPosition::START`. `Serialize` writes a JSON string with the text of `Display`, and `Deserialize` reads such a string through `FromStr`.

### 5.5 Entries

```rust
/// One line that the command wrote, or one part of such a line.
#[serde(deny_unknown_fields)]
pub struct LogLine {
    /// When the wrapper read the line from the command.
    pub at: Timestamp,
    pub stream: LogStream,
    /// True when this entry continues the latest entry of the same stream before it: the two
    /// are parts of one line of output. The writer ends an entry before the line ends when
    /// the line is longer than one entry holds; whether it has other reasons is its own
    /// decision and changes nothing for a reader.
    pub continued: bool,
    /// The text of the line without its line feed, after masking.
    pub text: String,
}

/// The note that stands for the dropped middle of a log.
#[serde(deny_unknown_fields)]
pub struct LogGap {
    /// When the wrapper wrote the note, which is the time of the latest drop.
    pub at: Timestamp,
    /// How many bytes of entries were dropped, with their prefixes and line feeds: the
    /// distance in positions between the note and the entry after it. At least 1 in a file.
    pub bytes: u64,
    /// How many entries were dropped. At least 1 in a file.
    pub lines: u64,
}

/// One entry of a step log.
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LogEntry {
    /// `"kind": "line"`
    Line(LogLine),
    /// `"kind": "gap"`
    Gap(LogGap),
}
```

### 5.6 Writing and reading an entry

```rust
/// Appends to `out` the line of a log file that holds one line of output, with its line
/// feed. This is what the wrapper calls for every line; it needs no `LogEntry`.
pub fn encode_line(
    out: &mut Vec<u8>,
    at: Timestamp,
    stream: LogStream,
    continued: bool,
    text: &str,
) -> Result<(), LogEncodeError>;

impl LogEntry {
    /// Appends to `out` the line of a log file that holds this entry, with its line feed.
    pub fn encode(&self, out: &mut Vec<u8>) -> Result<(), LogEncodeError>;

    /// The entry that one line of a log file holds. `line` is the line without its line
    /// feed.
    pub fn decode(line: &[u8]) -> Result<LogEntry, LogDecodeError>;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LogEncodeError {
    /// `len` is the length of the text in bytes.
    #[error("the text of a log line has {len} bytes, more than the 16384 that one entry holds")]
    TextTooLong { len: usize },

    /// `index` is the place of the first line feed in the text, in bytes.
    #[error("the text of a log line holds a line feed at byte {index}")]
    LineFeed { index: usize },

    /// A note for nothing: `bytes` or `lines` is 0.
    #[error("a gap note for {bytes} bytes in {lines} lines is not valid: both numbers are at least 1")]
    EmptyGap { bytes: u64, lines: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LogDecodeError {
    /// `len` is the length of the line in bytes.
    #[error("a log line has {len} bytes, more than the 16413 of the longest entry")]
    TooLong { len: usize },

    /// `index` is the place of the first line feed in the line, in bytes.
    #[error("a log line holds a line feed at byte {index}")]
    LineFeed { index: usize },

    /// `valid_up_to` is the number of bytes from the start of the line that are valid UTF-8.
    #[error("a log line is not valid UTF-8 from byte {valid_up_to} on")]
    NotUtf8 { valid_up_to: usize },

    /// `start` holds the first 29 characters of the line, or all of it when it has fewer.
    #[error(
        "a log line starts with {start:?}, which is not a timestamp with milliseconds, a space, one of out, err and gap, and a space or a plus sign"
    )]
    Prefix { start: String },

    /// `text` holds the first 64 characters after the prefix, or all of them when there are
    /// fewer.
    #[error(
        "the gap note {text:?} is malformed: expected the form bytes=1048576 lines=20000, with both numbers at least 1"
    )]
    Gap { text: String },
}
```

### 5.7 Header

```rust
/// The first line of a log file of format version 1.
pub struct LogHeader {
    /// The position of the note, when the file has one.
    pub gap_at: Option<LogPosition>,
}

impl LogHeader {
    /// Appends the header line to `out`, with its line feed. It cannot fail.
    pub fn encode(&self, out: &mut Vec<u8>);

    /// The header that a log file starts with, and the length of the header in bytes, with
    /// its line feed. `start` is the first bytes of the file, at least up to the first line
    /// feed; what follows that line feed is not looked at.
    pub fn decode(start: &[u8]) -> Result<(LogHeader, usize), LogHeaderError>;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LogHeaderError {
    /// The file was written by a newer Pero.
    #[error("the step log has a format that this version of Pero does not read")]
    Unsupported {
        #[source]
        source: FormatVersionError,
    },

    /// `start` holds the bytes before the first line feed, at most the first 36 of them,
    /// with bytes that are not UTF-8 replaced.
    #[error(
        "a step log starts with {start:?}, which is not a header such as pero-log 1 or pero-log 1 gap=45"
    )]
    Malformed { start: String },
}
```

`LogHeader::default()` is the header without a note.

### 5.8 Map

```rust
/// Converts between positions and offsets in one log file, as the file was when it was
/// opened. An offset is a number of bytes from the start of the file.
pub struct LogMap { /* private */ }

impl LogMap {
    /// The map of a file whose header names no note. `header_len` is the length that
    /// `LogHeader::decode` returned.
    pub fn without_gap(header_len: usize) -> LogMap;

    /// The map of a file with a note: `at` is `LogHeader::gap_at`, and `gap` is the note that
    /// was read at that place. Only `gap.bytes` and `gap.lines` are used.
    pub fn with_gap(header_len: usize, at: LogPosition, gap: &LogGap) -> LogMap;

    /// The offset at which to start reading in order to get everything from `position` on.
    /// For a position inside the dropped middle it is the offset of the note.
    pub fn offset_of(&self, position: LogPosition) -> u64;

    /// The position of the entry that starts at `offset`. For the offset after the last
    /// complete entry it is the end of the log.
    pub fn position_of(&self, offset: u64) -> LogPosition;
}
```

The developer may make these four functions `const`.

### 5.9 How a reader uses the interface

This procedure is the reference for statements F2 to F5 and F8 and for the test cases, which call it `read_after(file, after)`. `file` is the bytes of one version of a log file that has its header (F7.1, F8.1), and `after` is a position. It returns a list of entries, each with its position, and the position to continue from. Task 112 builds its reading on the same steps, with one open handle of a file in place of the bytes (F8.1, section 10).

1. Give the first `MAX_HEADER_LEN` bytes of the file, or all of it when it is shorter, to `LogHeader::decode`. It returns the header and `header_len`.
2. When `header.gap_at` is `None`, the map is `LogMap::without_gap(header_len)`. When it is `Some(at)`, the note is the line that starts at the offset `header_len + at.get()`. It ends before the first line feed from there on, and that line feed is among the `MAX_GAP_LEN` bytes that start at the offset. `LogEntry::decode` of that line gives `LogEntry::Gap(note)`, and the map is `LogMap::with_gap(header_len, at, &note)`.
3. Reading starts at `offset = map.offset_of(after)`. In a file that keeps the rules of F6, and for a position that statement F3 allows, this offset is not beyond the end of the file and is either `header_len` or directly after a line feed.
4. While there is a line feed at or after `offset`: the line is the bytes from `offset` up to that line feed; `LogEntry::decode` of it is an entry, and its position is `map.position_of(offset)`; `offset` then moves to the byte after the line feed.
5. The position to continue from is `map.position_of(offset)`. The bytes after the last line feed are not read.

## 6. Behaviour

“Reading” a type from JSON means `serde_json::from_str` for that type, and “writing” it means `serde_json::to_string`. “The bytes of an entry” are what `encode` appends to an empty `Vec`. The names e1 to e7, g3, g4, E1 to E4 and C1 to C3 are the examples of section 7. In this section `h` is a header length, `a` the position of a note, `d` the `bytes` of a note and `n` the length of the note’s line with its line feed.

The letters of the statements: G general, S stream, P position, W writing an entry, R reading an entry, H header, M map, F files, J JSON, K schemas, X workspace.

### General

- G1. No function of the module panics, whatever it is given: `LogEntry::decode` and `LogHeader::decode` for any bytes of any length, `FromStr` of `LogPosition` for any text, and the functions of `LogMap` for any numbers.
- G2. The types have the traits of the “Derives” list of section 5, and all of them, the errors included, are `Send + Sync + 'static`.
- G3. The module does no input or output, reads no clock and does not use Tokio. It names no file and no folder.

### Stream

- S1. `LogStream::Out` has the text `out` and `LogStream::Err` the text `err`. `as_str`, `Display` and the JSON string all give that text.
- S2. Reading from JSON accepts exactly the strings `"out"` and `"err"`. It rejects every other string, such as `"Out"`, `"OUT"`, `"stdout"`, `"output"`, `"error"`, `"gap"` and `""`, and a number, a boolean, `null` and a list.

### Position

- P1. `LogPosition::new(n).get()` is `n` for every `n`. `LogPosition::START` is `LogPosition::new(0)`, and so is `LogPosition::default()`. Positions compare as their numbers do.
- P2. `Display` writes the number in decimal, with no sign, no leading zeros and no separators: `0`, `131`, `18446744073709551615`.
- P3. `FromStr` accepts exactly the texts that `Display` writes: `0`, or one to twenty ASCII digits that do not start with `0` and give a number of at most 18446744073709551615. The result is the position with that number.
- P4. Every other text gives `Err(LogPositionError::Malformed { value })` with the whole text in `value`: the empty text, leading zeros (`00`, `01`), a sign (`+1`, `-1`, `-0`), a space before or after, a line feed after, a fraction (`1.0`), an exponent (`1e3`), `0x10`, `1_000`, digits outside ASCII, letters, and a number above 18446744073709551615.
- P5. In JSON a position is a string with the text of P2, for example `"131"`. Reading accepts a JSON string that P3 accepts and nothing else: a JSON number such as `131`, `null`, a boolean, a list and an object are rejected. For a string that P3 does not accept, the text of the `serde_json` error contains the `Display` text of the `LogPositionError`.

### Writing an entry

- W1. `encode_line(out, at, stream, continued, text)` appends to `out`, in this order: the 24 bytes that `Display` of `at` gives; a space; the text of the stream (S1); a space, or `+` when `continued` is true; the bytes of `text`; a line feed. That is `LINE_PREFIX_LEN + text.len() + 1` bytes. What `out` held before stays in front of them, unchanged. The result is `Ok(())`.
- W2. Every text of at most `MAX_TEXT_LEN` bytes that holds no line feed is accepted and written as it is: the empty text, spaces and tabs at both ends, a carriage return anywhere, a NUL byte, the escape sequences of a terminal, characters outside ASCII, and a text that looks like a log line itself.
- W3. `encode_line` checks in this order and returns the first failure: a text of more than `MAX_TEXT_LEN` bytes gives `Err(LogEncodeError::TextTooLong { len })` with `len` equal to `text.len()`; a line feed in the text gives `Err(LogEncodeError::LineFeed { index })` with the place of the first one in bytes. After an error `out` is exactly as it was before the call.
- W4. The time is always written with three digits of milliseconds: `2026-12-25T03:00:00.000Z` for a whole second, `1970-01-01T00:00:00.000Z` for `Timestamp::UNIX_EPOCH`, `9998-12-31T23:59:59.999Z` for `Timestamp::MAX`.
- W5. `LogEntry::Line(line).encode(out)` does what `encode_line(out, line.at, line.stream, line.continued, &line.text)` does, the errors included.
- W6. `LogEntry::Gap(gap).encode(out)` appends: the time as in W1; the text ` gap bytes=`, which begins with a space; `gap.bytes` in decimal; the text ` lines=`, which begins with a space; `gap.lines` in decimal; a line feed. The numbers have no sign, no leading zeros and no separators. That is 43 bytes plus the digits of the two numbers, at most `MAX_GAP_LEN`. What `out` held before stays in front.
- W7. A note with `bytes` equal to 0 or `lines` equal to 0 gives `Err(LogEncodeError::EmptyGap { bytes, lines })` with the two numbers of the note, and `out` is as it was.
- W8. `Display` of a `LogEncodeError` gives the texts of section 5.6, for example `the text of a log line has 16385 bytes, more than the 16384 that one entry holds`, `the text of a log line holds a line feed at byte 1`, `a gap note for 0 bytes in 3 lines is not valid: both numbers are at least 1`.

### Reading an entry

- R1. For every entry `e` that `encode` accepts, `LogEntry::decode` of its bytes without the last line feed gives `Ok(e)`.
- R2. For every `line` that `decode` accepts, `encode` of the result appends exactly `line` and a line feed. So an entry has one byte form and a line holds one entry.
- R3. `decode(line)` checks in this order and returns the first failure:
  1. `line` is longer than `MAX_LINE_LEN` bytes: `Err(LogDecodeError::TooLong { len })` with `len` equal to `line.len()`.
  2. `line` holds a line feed: `Err(LogDecodeError::LineFeed { index })` with the place of the first one. This is what a caller gets that passes the line with its line feed.
  3. `line` is not valid UTF-8: `Err(LogDecodeError::NotUtf8 { valid_up_to })`, where `valid_up_to` is the number of bytes from the start that are valid, as `std::str::Utf8Error::valid_up_to` gives it.
  4. The prefix is not valid (R4): `Err(LogDecodeError::Prefix { start })`.
  5. The marker is `gap` and the rest is not valid (R6): `Err(LogDecodeError::Gap { text })`.
- R4. The prefix is valid when all of this holds: the line has at least `LINE_PREFIX_LEN` bytes; bytes 0 to 23 have the form `dddd-dd-ddTdd:dd:dd.dddZ`, where `d` is an ASCII digit, and are a time that `Timestamp` reads, which means a real date and time of day from `1970-01-01T00:00:00.000Z` to `9998-12-31T23:59:59.999Z`; byte 24 is a space; bytes 25 to 27 are `out`, `err` or `gap`; byte 28 is a space, or `+` after `out` and after `err` only. A time without milliseconds, with a lower-case `t` or `z`, with an offset in place of `Z`, with the second 60 or with a day that the month does not have is not valid. In the error, `start` holds the first 29 characters of the line, characters and not bytes, or the whole line when it has fewer.
- R5. For `out` and `err` the result is `LogEntry::Line` with `at` equal to the time, `stream` the stream of the marker, `continued` true exactly when byte 28 is `+`, and `text` everything after byte 28 as it is. Nothing is trimmed and nothing is interpreted: spaces at both ends, a carriage return and a text that looks like a prefix or like a note stay. The text may be empty.
- R6. For `gap` the bytes after the prefix must be exactly `bytes=`, a number, ` lines=` with one space before it, and a number, where a number is one to twenty ASCII digits that do not start with `0` and give at most 18446744073709551615; so both are at least 1. The result is `LogEntry::Gap` with the time and the two numbers. Anything else, such as a number that is 0 or has a leading zero or a sign, two spaces, a space or a carriage return at the end, the two parts in the other order, or one part missing, gives the error of R3, step 5, in which `text` holds the first 64 characters of what follows the prefix, or all of it when it is shorter.
- R7. `Display` of a `LogDecodeError` gives the texts of section 5.6, for example `a log line has 16414 bytes, more than the 16413 of the longest entry`, `a log line holds a line feed at byte 33`, `a log line is not valid UTF-8 from byte 31 on`.

### Header

- H1. `LogHeader { gap_at: None }.encode(out)` appends `pero-log 1` and a line feed, 11 bytes. With `gap_at: Some(p)` it appends `pero-log 1 gap=`, the text of `p` (P2) and a line feed: 18 bytes for the position 45, and `MAX_HEADER_LEN` bytes for the largest position. What `out` held before stays in front.
- H2. `LogHeader::decode(start)` returns the header and its length in bytes, with the line feed. It looks at nothing after the first line feed of `start`: any bytes may follow. For every header, `decode` of what `encode` wrote gives that header and the number of bytes written. For every `start` that `decode` accepts, `encode` of the result writes exactly the first bytes of `start`, as many as the returned length.
- H3. `decode` checks in this order and returns the first failure:
  1. `start` begins with `pero-log `, with one space, followed by a format version: a number from 1 to 4294967295 in decimal without leading zeros, followed by a space or a line feed. Otherwise `Err(LogHeaderError::Malformed { start })`.
  2. The version is not above 1. Otherwise `Err(LogHeaderError::Unsupported { source: FormatVersionError::Unsupported { found, newest: 1 } })` with the version in `found`, whatever follows the version: the rest of a newer header may hold anything, and need not end with a line feed within `start`.
  3. For version 1, what follows the version is a line feed, or ` gap=`, a number from 0 to 18446744073709551615 in decimal without leading zeros, and a line feed. Otherwise `Err(LogHeaderError::Malformed { start })`.
- H4. `Malformed` is the result for, among others: no bytes at all; a header without its line feed, such as `pero-log 1` and `pero-log 1 gap=45` with nothing after them; `pero-log 2` with nothing after it; `pero-log` and `pero-log ` alone; a version that is 0, has a leading zero or a sign, or is above 4294967295; a space before the line feed; a carriage return before the line feed; `gap=` without a number, with a leading zero, with a sign or with a number above 18446744073709551615; a second `gap=`; another word in place of `gap`; upper-case letters; two spaces where one belongs; a byte order mark or a space before `pero-log`; a file that starts with an entry.
- H5. In `Malformed`, `start` holds the bytes of the input before its first line feed, or all of them when there is none, cut to the first 36 bytes and turned into text as `String::from_utf8_lossy` does.
- H6. `Display` gives the texts of section 5.7. `std::error::Error::source` of `Unsupported` is the `FormatVersionError`, whose text is for example `format version 2 is newer than this version of Pero reads (up to 1)`; the source of `Malformed` is `None`.

### Map

- M1. For `LogMap::without_gap(h)`: `offset_of(p)` is `h + p`, and `position_of(o)` is `o − h`, or the start when `o` is below `h`.
- M2. For `LogMap::with_gap(h, a, gap)`, with `d` equal to `gap.bytes` and `n` as M3 says:

  | `p` | `offset_of(p)` |
  | --- | --- |
  | `p ≤ a` | `h + p` |
  | `a < p < a + d` | `h + a`, the offset of the note |
  | `p ≥ a + d` | `h + a + n + (p − a − d)` |

  | `o` | `position_of(o)` |
  | --- | --- |
  | `o ≤ h + a` | `o − h`, or the start when `o` is below `h` |
  | `h + a < o < h + a + n` | `a`, the position of the note |
  | `o ≥ h + a + n` | `a + d + (o − h − a − n)` |

  For a note with `bytes` equal to 0, which `encode` refuses and no file holds, the first and the third row of the first table both apply to `p = a`, and they give two different offsets. Which of the two `offset_of` returns there is not part of the contract, and no test relies on it. G1 holds for such a note as for every other.

- M3. `n` is 43 plus the number of decimal digits of `gap.bytes` plus the number of decimal digits of `gap.lines`: exactly the number of bytes that `encode` writes for that note. The time of the note plays no part: two maps built with notes that differ only in `at` are equal, and a map with a note is not equal to a map without one.
- M4. Every sum saturates at `u64::MAX`, and no difference goes below zero. Nothing wraps and nothing panics, also for `header_len` equal to `usize::MAX`, a note at the position `u64::MAX` and a note of `u64::MAX` bytes.
- M5. Where nothing saturates: with a note, `position_of(offset_of(p))` is `p` for `p ≤ a` and for `p ≥ a + d`, and `a` for the positions between; `offset_of(position_of(o))` is `o` for `h ≤ o ≤ h + a` and for `o ≥ h + a + n`, and `h + a` for the offsets between. Without a note both give the value back, for `o ≥ h`. Neither function ever decreases when its argument grows.

### Files

- F1. A log file of format version 1 is the bytes that `LogHeader::encode` writes, followed by the bytes of its entries in order. E1 to E4 are such files, byte for byte.
- F2. The first entry after the header has the position 0. A line of `n` bytes, with its line feed, at the position `p` is followed by the position `p + n`. The note has the position that the header names and takes no room of its own: the entry after it has the position `gap_at + bytes`.
- F3. For a file that keeps the rules of F6, the procedure of section 5.9 returns:
  - for the position of an entry of the head or of the tail: that entry and all entries after it, each with its position;
  - for the position of the note, which is also the position of the first dropped entry, and for every position of a dropped entry: the note, with the position `gap_at`, and all entries after it. The reader thus learns that entries are missing;
  - for the end of the log: no entries;
  - and in every case, as the position to continue from, the end of the log.
- F4. Bytes after the last line feed of a file are an entry that is being written. They are not part of the log: the procedure does not return them, and the end of the log is the position after the last complete entry.
- F5. Dropping the middle changes no position. An entry that is in the file before and after a drop has the same position in both, and the end of the log never moves back.
- F6. The rules of a whole file. The writer of the file keeps them, and no function here checks them:
  1. The file has at most one note.
  2. The header has `gap=` exactly when the file has a note, and the line of the note starts exactly `gap_at` bytes after the header. So the entries before the note, the head, are exactly the first `gap_at` bytes of entries ever written to the log; `gap_at` may be 0.
  3. Only whole entries are dropped, and the dropped entries are one run of neighbours in the order of writing. A later drop only makes that run longer.
  4. `bytes` and `lines` of the note count everything dropped since the log began: the bytes of the dropped entries with their line feeds, and the number of those entries.
  5. An entry is appended whole, with its line feed. So the bytes after the last line feed are always the beginning of one entry.
  6. Every entry is one that `encode` accepts.
  7. An entry with `+` continues the latest entry of the same stream that was written before it. When that entry was dropped, the entry with `+` stays as it is, as e5 does in E4.
  8. A secret value that the output of one stream holds does not reach the file. It is masked wherever it lies in that output: inside one entry, across the cut between two entries of one line, across a line feed when the value holds one, and across the border between two reads from the command. The writer therefore masks the output of each stream as one run of bytes, before it cuts that output into lines and into entries, and never one entry at a time. While the last bytes that it has read from a stream may be the beginning of a secret value, it puts them into no entry: it holds them back until the next bytes complete the secret value, which is then masked, or until the next bytes or the end of the stream show that none began there. These are always fewer bytes than the longest secret value has. So the texts of the entries of one stream, read in the order of writing and with an entry with `+` directly after the entry it continues, show no secret value that the command wrote. A secret value in this rule is a value that the mask looks for; which values those are, and what the mask puts in their place, is not defined here (A14).
- F7. How a file changes. F1 to F6 describe a file at one moment; these rules say how it gets from one moment to the next. The writer of the file keeps them, and no function here checks them:
  1. The file is created empty, and the first bytes written to it are the header. Until the line feed of the header is in the file, the file holds no line feed and fewer than `MAX_HEADER_LEN` bytes. It is then a log that has no entries yet, and its end is the position 0. `LogHeader::decode` answers `Malformed` for its bytes (H4), and the procedure of section 5.9 is not for it.
  2. The file of a log changes in two ways only: bytes are appended at its end, or a new file takes its place as a whole (rule 4). No byte that is in a file is ever changed, and none is ever removed: nothing is written over, nothing is inserted, and a file is never made shorter.
  3. After the header, the appended bytes are entries (F6.5, F6.6). An entry of which only the beginning has reached the file can only be completed, by exactly the bytes that it still lacks; until then it is not part of the log (F4).
  4. A replacement is how the middle is dropped: a header and a note cannot change in place. The writer writes the new file whole under another name, with its header, the entries that it keeps and the note. The new file gets the name of the log only when it is complete, and by one rename, so the name of the log leads at every moment either to the replaced file or to the new one. From the rename on the writer appends to the new file, and the replaced file is never written again. The new file keeps F6, and F5 holds between the two: every line of output in the replaced file is in the new file at the same position or is one of the entries that its note counts, and the end of the new file is not before the end of the replaced file.
  5. Nothing but its writer changes the bytes of a log file. Whoever else removes a log, as the retention does, removes the whole file.
- F8. Reading a file that changes. What F7 gives a reader, and the reader’s own part:
  1. A version of a log is its file as it is at one moment; a later version is one that the writer has made from it by the changes of F7. A version that has its header is a file as F1 and F6 describe it, with the bytes after its last line feed as F4 says, so F2 and F3 hold for it. In the file behind one open handle the header, the note and the offset of every entry never change, and the file only grows; a handle that was opened before a replacement goes on showing the replaced file. So all the bytes that a reader gets through one handle, whenever it reads them, belong to one version, the one that the handle shows at the last read. The reader’s part, which no function here checks: it does all the reading of one request through one handle, opened once. A handle that is opened after the reading through another has ended shows the same version or a later one.
  2. An offset, a header and a `LogMap` belong to the version they were taken from. What a reader carries from one version to a later one is a position, and nothing else: the position of an entry of a version, the position of its note and its end are, in every later version of the same log, positions that F3 allows.
  3. So for a reader that follows a log, which runs the procedure of section 5.9 on one version after another, none earlier than the one before, each time with the position to continue from that the run before returned, and the first time with the position 0 or another one that F3 allows in that version (a version that has no header yet gives no entries and the position 0, by F7.1):
     - the positions to continue from never decrease;
     - each run returns the lines of output from the position it was given up to the position it returns, all of them but those in the dropped part of its version, and it returns the note exactly when it leaves any out;
     - no line of output is returned twice. A note can come again in a later run, then with larger numbers.

### JSON

- J1. Writing a `LogEntry` gives an object with the member `kind` first and then the members of the variant in the order of section 5.5. For `Line`: `kind` equal to `"line"`, then `at`, `stream`, `continued`, `text`. For `Gap`: `kind` equal to `"gap"`, then `at`, `bytes`, `lines`. Every member is always written. `at` is written with milliseconds, `continued` as `true` or `false`, and `bytes` and `lines` as whole numbers. C1 to C3 show the exact text.
- J2. Reading accepts what is valid and not canonical, and gives the same value: the members in any order, `kind` at any place, any white space between the tokens, `at` without the fraction.
- J3. Reading rejects:
  - a missing member, whichever it is, `kind` included;
  - a member that the variant does not have, also one that the other variant has, such as `bytes` in a line and `text` in a note;
  - a `kind` that is not `"line"` or `"gap"`, such as `"Line"`, `"note"` or `"out"`, and a `kind` that is not a string;
  - a value of the wrong JSON type, `null` included: for example `"continued": "false"`, `"continued": 0`, `"text": 5`, `"bytes": "86"`;
  - an `at` that `Timestamp` does not read and a `stream` that S2 rejects;
  - `bytes` or `lines` that is negative, has a fraction, also `86.0`, or is above 18446744073709551615;
  - a member that occurs twice;
  - a string, a number, a boolean, `null`, the empty list and the empty object in place of the entry.
- J4. The types are plain data. Reading and writing JSON apply none of the checks of W3 and W7: a line whose text holds a line feed or is longer than `MAX_TEXT_LEN`, and a note with 0 bytes or 0 lines, are read and written like any other. `encode` then refuses them.
- J5. `LogLine` and `LogGap` on their own are written as the same objects without `kind`. Reading them rejects a member `kind`, any other unknown member and a missing member.
- J6. Not part of the contract, and no test relies on it either way: what `serde`’s derived readers accept beyond the written form, which is an entry, a line or a note given as a list of its members in order, and a stream given as an object with one member. The schemas of K2 to K4 do not allow these forms.

### Schemas

- K1. The schema of `LogPosition` is `{"type": "string", "pattern": "^(0|[1-9][0-9]{0,19})$"}`. It is written in place wherever a type has a member of this type, and makes no entry under `$defs`. The pattern is wider than P3 by the twenty-digit numbers above 18446744073709551615.
- K2. The schema of `LogStream` allows exactly the strings `out` and `err`. `schemars` writes it either as one `enum` list or as a `oneOf` list of entries with `const`; both are accepted.
- K3. The schema of `LogEntry` is a `oneOf` list of two object schemas, for the line and then for the note. Each has `"type": "object"`, `"additionalProperties": false`, a `required` list that names every member of J1 with `kind`, and a property `kind` with `"const"` equal to `line` or `gap`.
- K4. The schemas of `LogLine` and of `LogGap` are objects with `"additionalProperties": false` and a `required` list that names every member.
- K5. In these schemas `at` has the schema of `Timestamp`; `continued` is a `boolean`; `text` is a `string` with no `maxLength` and no `pattern`; `bytes` and `lines` are of the type `integer` with `"minimum": 0`.

### Workspace

- X1. `scripts/check.sh` passes in the task worktree.
- X2. The branch changes `crates/pero-contracts/src/lib.rs` exactly as section 3 says, and changes no manifest and not `Cargo.lock`.
- X3. Every public item of the module has a documentation comment. The module documentation describes the file format of section 5.1 and gives, in short, the rules that the writer and the reader of a file keep: the rules of a whole file, with masking before cutting (F6), how a file changes (F7), and one handle for one request (F8.1).

## 7. Examples

In this section `line(at, stream, continued, text)` stands for `LogEntry::Line(LogLine { .. })` with these members and `gap(at, bytes, lines)` for `LogEntry::Gap(LogGap { .. })`.

Seven lines of output, written to one log in this order:

| Name | Entry | Its line in the file, without the line feed | Bytes with the line feed | Position |
| --- | --- | --- | --- | --- |
| e1 | `line("2026-12-10T03:00:02.500Z", Out, false, "fetching page 1")` | `2026-12-10T03:00:02.500Z out fetching page 1` | 45 | 0 |
| e2 | `line("2026-12-10T03:00:02.731Z", Err, false, "warning: slow response")` | `2026-12-10T03:00:02.731Z err warning: slow response` | 52 | 45 |
| e3 | `line("2026-12-10T03:00:03.004Z", Out, false, "done")` | `2026-12-10T03:00:03.004Z out done` | 34 | 97 |
| e4 | `line("2026-12-10T03:00:04.000Z", Out, false, "fetching page 2")` | `2026-12-10T03:00:04.000Z out fetching page 2` | 45 | 131 |
| e5 | `line("2026-12-10T03:00:04.250Z", Out, true, " (retry)")` | `2026-12-10T03:00:04.250Z out+ (retry)` | 38 | 176 |
| e6 | `line("2026-12-10T03:00:05.000Z", Err, false, "")` | `2026-12-10T03:00:05.000Z err` and one space | 30 | 214 |
| e7 | `line("2026-12-10T03:00:06.000Z", Out, false, "bye")` | `2026-12-10T03:00:06.000Z out bye` | 33 | 244 |

The position after e7 is 277. The text of e5 begins with a space, and e5 continues e4. The text of e6 is empty, so its line ends with the space of byte 28.

Two notes:

| Name | Entry | Its line in the file, without the line feed | Bytes with the line feed | Stands for |
| --- | --- | --- | --- | --- |
| g3 | `gap("2026-12-10T03:00:05.100Z", 86, 2)` | `2026-12-10T03:00:05.100Z gap bytes=86 lines=2` | 46 | e2 and e3: 52 + 34 bytes |
| g4 | `gap("2026-12-10T03:00:06.100Z", 131, 3)` | `2026-12-10T03:00:06.100Z gap bytes=131 lines=3` | 47 | e2, e3 and e4: 52 + 34 + 45 bytes |

Four files show the same log at four moments. The cap of this log is tiny, so that the examples stay short. Every line below ends with one line feed, and a file holds nothing else. They are four versions in the sense of F8.1, and they keep F7: E2 came from E1 by two appended entries, and E3 and E4 are each a new file that replaced the one before it and then got one more entry.

E1, after the first three lines. 142 bytes; the header has 11. The end of the log is 131.

```text
pero-log 1
2026-12-10T03:00:02.500Z out fetching page 1
2026-12-10T03:00:02.731Z err warning: slow response
2026-12-10T03:00:03.004Z out done
```

E2, after two more lines. 225 bytes. The end of the log is 214.

```text
pero-log 1
2026-12-10T03:00:02.500Z out fetching page 1
2026-12-10T03:00:02.731Z err warning: slow response
2026-12-10T03:00:03.004Z out done
2026-12-10T03:00:04.000Z out fetching page 2
2026-12-10T03:00:04.250Z out+ (retry)
```

E3, after the wrapper dropped e2 and e3 and then wrote e6: the header with `gap=45`, e1, g3, e4, e5, e6. 222 bytes; the header has 18. The end of the log is 244. The offsets in the file: e1 at 18, the note at 63, e4 at 109, e5 at 154, e6 at 192. The last line is that of e6 and ends with a space.

```text
pero-log 1 gap=45
2026-12-10T03:00:02.500Z out fetching page 1
2026-12-10T03:00:05.100Z gap bytes=86 lines=2
2026-12-10T03:00:04.000Z out fetching page 2
2026-12-10T03:00:04.250Z out+ (retry)
2026-12-10T03:00:05.000Z err 
```

E4, after the wrapper dropped e4 as well and then wrote e7: the header with `gap=45`, e1, g4, e5, e6, e7. 211 bytes. The end of the log is 277. The offsets in the file: e1 at 18, the note at 63, e5 at 110, e6 at 148, e7 at 178. The line of e6 ends with a space.

```text
pero-log 1 gap=45
2026-12-10T03:00:02.500Z out fetching page 1
2026-12-10T03:00:06.100Z gap bytes=131 lines=3
2026-12-10T03:00:04.250Z out+ (retry)
2026-12-10T03:00:05.000Z err 
2026-12-10T03:00:06.000Z out bye
```

The note of E4 carries a later time than the entries after it: it was written at the second drop (decision L16).

Entries in JSON, each on one line and with no spaces:

C1, the entry e1:

```json
{"kind":"line","at":"2026-12-10T03:00:02.500Z","stream":"out","continued":false,"text":"fetching page 1"}
```

C2, the entry e5:

```json
{"kind":"line","at":"2026-12-10T03:00:04.250Z","stream":"out","continued":true,"text":" (retry)"}
```

C3, the note g3:

```json
{"kind":"gap","at":"2026-12-10T03:00:05.100Z","bytes":86,"lines":2}
```

## 8. Dependencies

No new crate enters the workspace, and no manifest changes.

| Dependency | Change | Reason |
| --- | --- | --- |
| `serde`, `schemars`, `thiserror` | None; `pero-contracts` depends on them already | The JSON form and the schema of an entry, of a stream and of a position; the error enums |
| `serde_json` | None. This task does not touch that line, wherever it stands: today it is under `[dev-dependencies]` of `pero-contracts`, 011 and 012 each move it to `[dependencies]`, and once one of them is merged it stays there | The module reads and writes no JSON itself. Only its unit tests use `serde_json` |

The module does not use `jiff` directly: the time of an entry is written and read through `Timestamp`.

Notes for the developer, not part of the contract:

- The base file `src/time.rs` has helpers that are visible inside the crate and may be used as they are: `has_shape`, `deserialize_text` and `string_schema`. The base files are not edited.
- A frozen acceptance test of 010 (its case 81) fails when a source file of the crate holds the text `unsafe_code` or `target_os`, in a comment too.
- An enum variant named `Err` works with the derives of `serde` and `schemars`; inside the module it is written with its path, `LogStream::Err`.
- A documentation comment on the variants of `LogStream` makes `schemars` write its schema as a `oneOf` list with `const`. K2 allows both shapes, so the comments stay.
- With `#[serde(tag = "kind")]` and variants that hold `LogLine` and `LogGap`, which both have `deny_unknown_fields`, the derives give J1 to J5 and K3 as they are. Checked: a member of the other variant is rejected, and so is a member that occurs twice.
- How `encode_line` formats the time is the developer’s choice, as long as the bytes are those of W1. It runs for every line of output of every step.

## 9. Files this task may touch

The task owns the crate `pero-contracts`, and in it:

- `crates/pero-contracts/src/step_log/**`, new;
- `crates/pero-contracts/src/lib.rs`, only as section 3 says;
- `docs/open-questions.md` and `tasks/015-contracts-log/**`.

The developer also writes the four unit tests of `test-cases.md`, cases 57 to 60 of kind U, next to the code in `src/step_log/`. The name of each starts with `case_` and the number of its case, as that file says; its case 61 looks for them.

The acceptance test author adds one test target, the folder `tests/acceptance/tests/contracts_step_log/` with its `main.rs`, and changes no other file under `tests/acceptance/`: `tests/acceptance/Cargo.toml` already lists `pero-contracts`, `schemars`, `serde` and `serde_json`. The tests need no async runtime, no clock and no files.

Shared files, in one place:

| File | Change |
| --- | --- |
| `crates/pero-contracts/src/lib.rs` | Four added lines, section 3 |
| `crates/pero-contracts/Cargo.toml` | None |
| Root `Cargo.toml` | None |
| `Cargo.lock` | None |
| `tests/acceptance/Cargo.toml` | None |

## 10. Split and notes for other tasks

This task stays one pull request. It proposes no new task.

Change that the board needs, for the main session:

- `013-contracts-api` gets `015` in “Depends on”, next to 011 and 012 (decision L2). Its design needs only this specification; its development needs the module merged.
- `112-state-logs` and `121-wrapper-logs` already depend on 015. Nothing else changes.

How the format takes the later waves, without building them now: the archive keeps the last 200 lines of a failed step as text, which a later task makes from entries; a step that runs in a container gets its log written by the daemon with the same functions. A new marker, a new member of the header or any other change of the file raises `LOG_FORMAT`; `LogHeader::decode` of an older Pero then answers `Unsupported` for the newer file and never misreads it.

Notes for existing tasks. They are advice from this design, not part of the contract, except where they name a statement: what the statement says is a rule, and the note only points to it. The main session passes these notes on to the tasks they name.

- 013: use `step_log::LogEntry` for an entry and `step_log::LogPosition` for a position, in requests and in answers. 013 decides the rest: how a request asks for the tail, for a search and for the entries after a position; how an attempt is chosen; whether every entry of an answer carries its position; the position to continue from; the limit of one answer, since the whole log is never returned; the errors for a position that does not belong to the log. Whether the attempt still runs comes from the step state, not from the log. Three things to know: the note is cumulative, so it says how much the file lost, which can be more than one follower missed; the first entry of an answer may have `continued` set, when the answer starts inside a long line; `text` may hold any character but a line feed, control characters included.
  - The limit of one answer has to count bytes, and not only entries. One entry holds up to 16 384 bytes of text, and JSON writes a control character as six bytes: 200 entries can be 3 MB in the file and close to 20 MB as JSON.
  - A note in an answer has the position `gap_at`. For a follower whose place was dropped, that is below the position it sent, and it is the position of an entry that the client may still show, the first dropped one; a later note of the same log can have that position again. So a client must not take an entry before its own position for an error, and must not tell entries apart by the position alone.
  - How much one follower missed is exact in bytes: the position after the note, which is the position of the note plus its `bytes`, less the position that the follower sent, or less the position of the note when the follower sent an earlier one. The number of lines that it missed cannot be computed: `lines` counts everything that the file lost.
  - A search that looks at one entry at a time does not find a text that lies across the cut between two entries of one long line.
  - F8.3 says what a client gets that follows a log and sends back, each time, the position to continue from.
- 112: build the reading on the steps of section 5.9.
  - F8.1 is a rule for 112: open the file once per request and do everything through that one handle. The wrapper may replace the file at any moment when it drops the middle (F7.4), and a handle keeps showing one version of the file, in which the header, the note and the offsets agree.
  - The header needs one read of `MAX_HEADER_LEN` bytes, and the note one read of `MAX_GAP_LEN` bytes at `header_len + gap_at`.
  - The tail: read backwards from the end in blocks. An entry starts at `header_len` or directly after a line feed, and is at most `MAX_LINE_LEN + 1` bytes long with its line feed. Leave out the bytes after the last line feed. The position of each entry is `position_of` of its offset.
  - Following: start at `offset_of(after)` and check that the offset is not beyond the end of the file and is `header_len` or follows a line feed. Otherwise the position does not belong to this log, and what the caller gets is for 112 and 013 to decide.
  - The search: look for the bytes in the text of a line, from byte `LINE_PREFIX_LEN` on, and decode only the lines that match. A note has no text to search. A text that lies across the cut between two entries of one long line is not found this way; whether the search joins the entries of a line is for 112 and 013 to decide. Reading a large log goes to `tokio::task::spawn_blocking`.
  - The limit of one answer counts bytes as well as entries (see the note for 013): one entry is up to `MAX_LINE_LEN + 1` bytes in the file.
  - A file that holds no line feed and fewer than `MAX_HEADER_LEN` bytes is a log whose header is not written yet (F7.1): it has no entries, its end is the position 0, and it is not given to `LogHeader::decode`. What a missing file means, and what a line that does not decode or a header that is `Malformed` or `Unsupported` becomes, is for 112 to decide; one damaged line should not fail a whole request.
  - `decode` returns an owned `LogEntry`. If the search needs a form that borrows the text, that is a contracts task.
- 121: F6 and F7 are the rules for the writer of a file. The points below are advice on how to keep them.
  - Write the header in the first write to the file (F7.1). Append whole entries, one or more per write, built with `encode_line`, with the time from the clock. Write nowhere but at the end of the file and never make it shorter (F7.2); after a write that stopped short, the next bytes are the rest of that entry (F7.3).
  - A line of output longer than `MAX_TEXT_LEN` bytes is cut into entries on a character boundary, so a part may be up to three bytes shorter than the limit; every part after the first has `continued` set. A part of a line may also be written out before the line ends for another reason, for example when the command stops writing for a while; the format takes that as it is.
  - Masking (F6.8): mask the bytes of each stream as they come from the command, in front of the cut into lines and into entries, not line by line and not entry by entry. This needs no more memory than the secret values and one entry: only the longest end of the bytes read that is the beginning of a secret value is held back, and it is let go when the bytes that follow show that no secret value begins there, or when the stream ends. A part of a line that is written out early leaves those bytes held back. Tests that 121 owes to F6.8: a secret that lies across byte 16 384 of a long line; a secret that arrives in two reads from the pipe; a secret value with a line feed in it; the end of a stream that looks like the beginning of a secret.
  - The text given to `encode_line` is a `&str`: what happens to bytes that are not UTF-8, to a carriage return before the line feed, and to a last line without a line feed is for 121 to decide. A last line without a line feed still becomes a complete entry.
  - Dropping the middle (F7.4, and F6.1 to F6.4 for the new file): write the new file in the folder of the log, so that the rename stays on one file system, with the header that names the position of the note, the head unchanged, one note with the cumulative numbers, and the tail; then rename it over the log and go on appending to it. The name of the new file before the rename is for 121 to decide. Whatever lists a step folder must not take that file for a log, and a wrapper that dies before the rename leaves it behind. How large the head and the tail are, and how often a drop happens, is for 121 to decide; each drop copies the kept part once, so it should not happen for every line.
- 151 to 153 and 161: the text of an entry is what the command printed, after masking. It may hold terminal escape sequences and control characters; what a terminal or a page shows is their decision. What `pero logs` prints is the output of a command and need not be the file format.
  - An entry can come with a position below the one that the client sent: a note has the position of the first dropped entry. That is no error. The position alone is not a key for an entry in a list either: a note can have the position of a line that the client still shows, and of an earlier note.
  - Joining an entry with the entries that continue it gives the line back, and by F6.8 that shows no secret.
- 110, 112, 120 and 200: the name of a log file and its place are not decided here, and neither is the name under which a replacement is written before the rename (F7.4). The concept asks for one file per attempt.
- 230: retention removes whole log files (F7.5). Nothing ever cuts into a log but the wrapper that writes it.

## 11. Assumptions

Each is recorded in `docs/open-questions.md` under `## 015-contracts-log`.

- A1. The format lives in a new module `pero_contracts::step_log`, and this task adds four lines to `src/lib.rs`, a base file that the 010 specification closed to later contract tasks.
- A2. A step log is a text file in UTF-8 with one entry per line and a fixed prefix, not JSON Lines.
- A3. A log file carries its format version in a header line, `pero-log 1`. The concept asks for a format version in workflow YAML and state files and does not say whether a log is one of them.
- A4. The markers are `out` and `err` for the two streams and `gap` for the note. There is no marker for lines of the wrapper itself.
- A5. The text of one entry has at most 16 384 bytes. A longer line of output is written as several entries, marked as continued with `+`.
- A6. The text of a line is kept as the command wrote it, after masking, with no escaping. It is valid UTF-8 and holds no line feed. What the wrapper does with bytes that are not UTF-8 and with a carriage return is for 121 to decide.
- A7. A dropped middle leaves one note at its place, with the number of bytes and of entries dropped since the log began, and the header names the position of the note.
- A8. A position in a log is the number of bytes of the lines of output written before it, whether or not they are still in the file. This task defines it. In JSON it is a string of digits.
- A9. The answers of the log commands carry entries with their parts, so 013 depends on this task.
- A10. Bytes after the last line feed of a log are not part of it. What a reader does with a line that does not decode is for 112 to decide; the format has no entry for “damaged”.
- A11. The time of a line is when the wrapper read it, and the time of a note is when the wrapper wrote it. The times in a file are not sorted.
- A12. Not defined by this task: the name and the place of a log file, the value of the size cap, when and how much the wrapper drops, the text that replaces a masked secret, and the retention of logs.
- A13. A log is not one of the state files of the concept’s table, which lists the run state, the step state and the step result. Like them it has one writer and no locks. Unlike them it is not written through a temporary file and a rename at every write: the concept’s rule “Writes always go through a temporary file and a rename” is knowingly not applied to an append, because a file of up to the cap cannot be written again for every line of output. In place of “A half-written file never exists” stand F4, F7.1 and F7.2: only the last bytes of a file can be half-written, an entry or the header, and they are not part of the log; and no byte that is in a file ever changes. The drop of the middle is the one write that follows the concept’s rule, with a new file and a rename (F7.4). A reader does all the reading of one request through one open handle, which shows one version of the file (F8.1). Nothing but the writer changes the bytes of a log, and whoever removes logs, as the retention does, removes whole files (F7.5). The name under which the new file is written is for 121 to decide.
- A14. Masking comes before cutting (F6.8). The entry limit of A5 puts a border inside a line that the concept does not have, and the concept does not say whether the mask works on single lines or on the output as it comes: it says “Secrets are masked in the wrapper, because every line passes through it”. The writer masks the output of each stream as one run of bytes, before it cuts it into lines and into entries, so that no cut between two entries, no line feed and no border between two reads lets a secret value through. For that it holds back fewer bytes than the longest secret value has. Which values the mask looks for and what it puts in their place stay with 121.
