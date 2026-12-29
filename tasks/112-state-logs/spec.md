# 112-state-logs: specification

Design pass 1, iteration 2. What was measured and what was run for this design is in `notes.md`; its part “Design, iteration 2” says how each finding of `design-review-1.md` was resolved.

## 1. Scope

Board line: “State store, crate `pero-state`. Reading step logs: tail, search, following from a position, one file per attempt.” It builds on the run store of 110, on the blocking helper of 114, on the log format of 015 and on the log command of 013, all merged. 151, 200, 220, 113 and 230 name it.

This task delivers, in the crate `pero-state`:

1. One more interface next to `RunStore`, `WorkflowStore` and `HistoryStore`: the trait `LogStore` with the one method `read_log`. It takes the request of the command `run_log` of 013 and gives its answer, so the rules B12 to B19 of 013 are kept in one place. The one read whose answer is not an answer of the command, a read that the bound of the store cut, is marked as such beside the answer (decision D2).
2. Its implementation for `FileStore`, over the step state of 110 and the log file that the wrapper of 121 writes at `AttemptFiles::log_file`. No file and no folder is added to the data root, and the store writes nothing.
3. The three ways of reading one log: the last entries (the tail), the entries that hold a text (the search), and the entries from a position on (how a log is followed), each within the two limits of a request and within one bound of the store on the bytes that one call reads.
4. What the reading does with everything that is not a healthy log: a log that is being written, a log that is replaced while it is read, a file without its header, a line that is no entry, a note that is not where the header says, a file that is something else.
5. Three unit test changes that close the backlog of 114 in this crate (section 10).

Out of scope:

- **The command.** `run_log` of the API, its access check, `validate`, the mapping of an error to a code, what is logged, and the limit of an answer in JSON: 151. The store checks no permission and reads no configuration.
- **Waiting.** The store never waits for output and reads no clock. Following a log is the client asking again (013, B20; concept, “Investigation commands”).
- **Writing a log.** The wrapper is the one writer (121). The size cap and the replacement of a log are 123. The member of the step result that says the wrapper gave up a log is 019.
- **Removing a log or a run:** 113 and 230.
- **Joining logs.** No call reads two attempts, joins the entries of one long line, compares two runs or gives the whole log.
- **A pattern search, a search that ignores case, an index of a log, a cache.** Decisions D9 and D5.
- **The probes of the preflight check** (220): they have no place in the layout (110, design review 1, finding 12), so nothing of them is a step log.
- Any change to `pero-contracts`, `pero-platform`, `pero-wrapper`, `crates/pero` or the acceptance test harness. The Parquet archive and S3 (`docs/later.md`): nothing is built for them; logs stay files on the machine there too, and the interface names no file.

## 2. Decisions

Each decision names what it follows from. Where neither the concept nor an approved specification decides, the decision is an assumption of section 13 and an entry of `docs/open-questions.md`.

| # | Decision | Why | Follows from |
| --- | --- | --- | --- |
| D1 | One trait `LogStore` with one method, `read_log(&RunLogRequest) -> LogRead`. The query is the contract type of 013 as it is; the answer is the contract type `RunLogResponse` inside a value of this crate | 013 assigns B12 to B19 to this task, and says that the store and the stub cannot differ in the limits. With the request as the input, the order of B13 (the step state first, the log after it) and the choice of the attempt (B12) are in one tested place, and 151 adds the access check, the codes and what it does with a cut read (D2), and nothing else | 013, section 11, “112: B12 to B19”; `CLAUDE.md`, “Interfaces that wait” |
| D2 | No new contract type. The store uses `RunLogRequest`, `RunLogResponse`, `LogItem`, `LogBudget`, `LogEntry`, `LogHeader`, `LogMap`, `LogPosition`, `StepKey`, `RunRef` and `StepState` as they are. Its own types are `LogStore`, `LogRead`, `DamagedLines`, `ReadLogError` and the constant `LOG_SCAN_LIMIT`. `LogRead::answer` is the answer of the command only when `cut` is `false`: the `answer` of a cut read is not an answer that `run_log` may give while B14, B15 and B17 of 013 read as they do, and no command sends it (section 12, “Contracts”, and note N5) | A contract type is a contracts task. What the store has to say beyond the answer of 013 (the read was cut; lines were passed over) is for the daemon, so it stands beside the answer, as `RunPage` of 114 does. The rules of 013 are rules for the answer of the command and have no exception. The store may return a cut read, because it says `cut` beside it and nothing of this task reaches the wire | `CLAUDE.md`, “Contracts are changed only by the contracts owner”; 013, B14, B15 and B17; 114, D3 and D7 |
| D3 | One call reads one attempt: the one the request names, or the last one of the step state. A position is a `LogPosition` in the log of that one attempt; the pair of the attempt number and the position is what a client carries | One file per attempt (concept, “Logs”); positions of different logs have nothing to do with each other (015). A step with retries is read attempt by attempt, by the caller, which knows the attempts from the step state | 013, B12, B18; 015, section 5.4 |
| D4 | The store reads the step state first, on the calling thread, and the log file after it. `ended` comes from the end time of the attempt in that state and from nothing else | 013, B13, in its words. Read in the other order, an answer could say “ended” for a log that was read before its last lines | 013, B13; 121, section 10 |
| D5 | Nothing is kept between two calls: no cache, no index, no open handle, no thread. One call opens the file once, reads through that one handle, and closes it | The lightness budget: an idle daemon holds nothing of this task. One handle per request is F8.1 of 015: behind one handle the header, the note and the offsets belong to one version of the file | `CLAUDE.md`, “Lightness budget”; 015, F8.1 |
| D6 | The size of the file is taken once, from the opened handle, and the call reads the file as its first that many bytes. Bytes that are appended later are not in the answer | A file only grows or is replaced as a whole (015, F7.2), so the first bytes of a file are an earlier version of it, and an answer from them is an answer from one version (013, B19) | 015, F7, F8.1 |
| D7 | The tail is read backwards from the end of the file in pieces of at most 65 536 bytes, and stops at the piece in which the budget refuses an entry. An entry starts at the end of the header or directly after a line feed, and no text holds a line feed, so every line feed in the file ends an entry | The tail of a log of any size costs the bytes of its answer and one or two pieces; the prototype read 65 572 bytes of a 72 MB log for the default tail | 015, section 10, note for 112; the brief of the task |
| D8 | One call reads at most `LOG_SCAN_LIMIT` = 67 108 864 bytes (64 MiB) of the file while it looks for entries. A read that ends there is *cut*: it gives what it found, says so in `LogRead::cut`, and a forward read gives the position to go on from | A search over a log of any size must not hold a blocking thread without a bound, and nothing else bounds it: until 123 a log has no cap. 64 MiB is above the cap of 50 MiB that the concept names, so a capped log is never cut; the price is a ceiling, because a cap can then never be set above the bound (N13). The prototype searched 64 MiB in 0.09 to 0.14 s for a short search text, and SR9 bounds the search of a line for every text. **Assumption A1, for the person** | `CLAUDE.md`, “Async runtime” (work that blocks for long); concept, “Logs” (about 50 MB) |
| D9 | The search is the one of 013: the bytes of the search text, exactly as written, inside the text of one entry. No pattern, no case folding, no joining of the parts of a long line, no new dependency. A line that does not hold the bytes is not decoded | 013, B17 and the comment of `RunLogRequest::search`; 015, section 10. The file holds the text after masking (015, F6.8), so the search never sees a secret value | 013, B17; `CLAUDE.md`, “Dependencies” |
| D10 | A line of the file that is no entry is *damaged*: it is passed over, it is in no answer, it never fails a call, and the call counts it in `LogRead::damaged`. This is the one exception to B19 of 013 | 013 and 015 leave it to this task, with the advice that one damaged line should not fail a whole request. The count is for the daemon’s log: the wire has no place for it. **Assumption A3** | 013, B19 and section 11; 015, section 10 |
| D11 | No error and no report of the store holds a byte of a log file or the search text. A header that is refused is reported with the path alone | `LogHeaderError::Malformed` carries the first 36 bytes of the file. If a link or a wrong file is where a log should be, those bytes are bytes of some other file, and an error text reaches the daemon’s log and can reach an answer. The search text is typed by a user and may be a value that must not be logged. **Assumption A7** | `CLAUDE.md`, “Errors” (a message never holds a secret value) |
| D12 | The log file itself is looked at without following a link and is opened only when the look showed a regular file; the kind is taken again from the opened handle. A link, a folder, a named pipe or anything else at the place of a log is an error, and is never opened. The folders on the way are not looked at one by one, and the step state is read by the rule of 110. So one call gives two answers in one folder: a link at `state.json` is followed (AT1), and a link at `attempt-<n>.log` beside it is an error (FI1) | The content of this one file is returned to a caller, so a link there would hand out another file; a named pipe would hold a thread in `open`. The step state in the same folder was read through the same folders a moment before, by the rule of 110, which follows links, so refusing a link on the way would refuse a log whose state the same call has just used. **Assumptions A5 and A6.** A5 is no new question: it is the third instance of the one that A5 of 114 asks the person | 114, D11 and A5; 111, code review 1, finding 1; the brief of the task |
| D13 | The work on the log file runs through `blocking::off_thread` of 114: on a blocking thread when the call is made on a Tokio runtime, in place outside one. Nothing else of the crate is added that names Tokio but the type of one more error field | `CLAUDE.md` names reading a large log as work for `spawn_blocking`; 114 made the one helper for it and asks 112 to use it | `CLAUDE.md`, “Async runtime”; 114, D14 |
| D14 | The store is total on `RunLogRequest`. It does not call `validate`: `after` without `attempt` is a position in the log of the latest attempt, and an empty search text is no search | The store must not panic or guess on a value that 151 should have refused, and a second copy of the rules of `validate` could differ from the first. **Assumption A2** | 013, `RunLogRequest::validate` |
| D15 | A header that names a note which is not at its place, and a run of `LOG_SCAN_LIMIT` bytes without a line feed, are errors of the call, not damaged lines | Without the note the positions of the file are not known, and without a line feed no position to go on from exists. Neither can come from the writer of 121 and 123. **Assumptions A8 and A9** | 015, design review 2, finding 3 |
| D16 | The test switch of the file helpers gets one more ability in test builds: an action that runs directly before the n-th file operation. The unit tests use it to change a file between two operations of one call | F8.1 owes a test in which a file is replaced between two reads of one request, and a call cannot be interrupted from outside. The same ability closes finding 1 of the backlog of 114 | 110, L4; 015, design review 2, finding 2; 114, code review 1, finding 1 |

## 3. Changes outside the crate

- `docs/open-questions.md` gets the section `## 112-state-logs`, placed after the section of 114 and before the heading of 121, with an empty line on both sides. That also closes finding 4 of the backlog of 114 (the empty line before the heading of 121).
- No other file outside `crates/pero-state/`, `tests/acceptance/tests/state_logs/` and `tasks/112-state-logs/` changes. Section 12 names the contracts task that the board holds for the cut read, 021, and proposes one later task of this crate, 115; neither is needed to build this one.

## 4. The crate

The task owns `crates/pero-state/`. Section 11 lists the files.

New, all private but the names of section 5:

- `src/log_store.rs`: the trait and the values of section 5.
- `src/file/logs.rs`, with `src/file/logs/tests.rs`: the implementation and its unit tests.
- `src/error.rs` gets `ReadLogError`.
- `src/file/io.rs` gets two helpers and the test action of D16.

The rules L1, L3 and L5 of the 110 specification hold for the new code as they are written. Two rules read as follows:

- **L2, as 114 changed it and as it reads with this task.** The crate has no `unsafe`, no `cfg(target_os)` and no call to the operating system beyond `std::fs` and `pero_platform::write_atomic`. A log is read through one `std::fs::File`, with `std::io::Read` and `std::io::Seek` on it or with `std::os::unix::fs::FileExt`: that is the standard library’s reading of a file of `std::fs` and counts as `std::fs` for this rule. Both systems have it, so no code differs between them. The crate uses Tokio in the one private function `blocking::off_thread` and in the type of the field `source` of two errors, `ListRunsError::Worker` and `ReadLogError::Worker`, and for nothing else. It uses no clock, no timer, no randomness, no process and no signal function, and it starts no thread of its own. It logs nothing and prints nothing.
- **L4, as this task extends it.** Every file operation of the store goes through a private helper of `src/file/io.rs`. The task adds two: *open*, which opens a file for reading and takes its kind and its size from the opened handle, or says that nothing is at the path; and *read at*, which fills a buffer from an offset of an opened file. Each call of either is one file operation for the count and for the failure switch. A failure of the switch is reported as the system’s: `StorageError::Read` with the path of the file, for both. Under `cfg(test)`, and only there, an `Io` can also be given one action that it runs once, directly before the file operation with a given number, counted as the failure switch counts. The action is test code that changes files as another process would. Nothing of the switch or of the action exists in a build without `cfg(test)`.

`StorageError` gets no new variant: the look fails as `Inspect`, the open and every read of a log as `Read`.

`src/lib.rs` re-exports the new names. Its crate documentation names `LogStore` in place of the sentence about this task, and says that a log, like a listing of the runs, is read on a blocking thread when the call is made on a Tokio runtime. The comment at the head of `src/file/blocking.rs` names the second error field.

## 5. Interface

The crate root exports, in addition to what it exports today: `LogStore`, `LogRead`, `DamagedLines`, `LOG_SCAN_LIMIT` and `ReadLogError`. Nothing that it exports today changes.

### 5.1 Values

```rust
use pero_contracts::api::{RunLogRequest, RunLogResponse};
use pero_contracts::step_log::LogPosition;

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
```

### 5.2 The interface for step logs

```rust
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

impl LogStore for FileStore { /* … */ }
```

The trait is used through generics and asks for no `Send`, as the other three.

### 5.3 Errors

```rust
use pero_contracts::FormatVersionError;
use pero_contracts::api::RunRef;
use pero_contracts::state::StepKey;
use pero_contracts::step_log::LogPosition;

/// Why a step log was not read.
#[derive(Debug, thiserror::Error)]
pub enum ReadLogError {
    /// The command has no state in the run: the run does not exist, or it has no such
    /// command. `path` is where the step state would be.
    #[error("the step has no state: nothing is at {path}")]
    NoStepState {
        /// Where the step state would be.
        path: String,
    },
    /// The command has no attempt with the number asked for. `attempt` is the number of
    /// the request, and `None` when the request names none and the command has no attempt.
    #[error("the step {step} of the run {} has {}", .run.run_id, missing_attempt(.attempt))]
    NoAttempt {
        /// The run of the request.
        run: RunRef,
        /// The command of the request.
        step: StepKey,
        /// The number of the request.
        attempt: Option<u32>,
    },
    /// The attempt has ended, and nothing is where its log would be.
    #[error("the log {path} of an attempt that has ended is missing")]
    NoLog {
        /// Where the log would be.
        path: String,
    },
    /// `after` is not a position of the log.
    #[error("{after} is not a position of the log {path}")]
    NotAPosition {
        /// The log.
        path: String,
        /// The position of the request.
        after: LogPosition,
    },
    /// Something that is no regular file is where the log should be.
    #[error("the entry {path} is not a regular file")]
    NotAFile {
        /// The entry.
        path: String,
    },
    /// The file does not begin with the header of a step log.
    #[error("the file {path} does not begin with the header of a step log")]
    NotALog {
        /// The file.
        path: String,
    },
    /// The log was written by a newer Pero.
    #[error("the step log {path} has a format that this version of Pero does not read")]
    Unsupported {
        /// The file.
        path: String,
        /// The format version that was found, and the newest one that is read.
        #[source]
        source: FormatVersionError,
    },
    /// The header names a note, and no note is at that place.
    #[error("the step log {path} has no note at the position {at} that its header names")]
    NoNote {
        /// The file.
        path: String,
        /// The position that the header names.
        at: LogPosition,
    },
    /// The bytes that one call may read hold no line feed, and they are not the whole of
    /// what was to be read.
    #[error("the step log {path} has 67108864 bytes without a line feed")]
    NoLineEnd {
        /// The file.
        path: String,
    },
    /// The step state could not be read: the error that `RunStore::step_state` gives for
    /// the same run and command.
    #[error(transparent)]
    State(#[from] ReadStateError),
    /// The reading did not finish on its thread.
    #[error("the reading of the step log did not finish")]
    Worker {
        /// What the runtime says of the task.
        #[source]
        source: tokio::task::JoinError,
    },
    /// The storage refused the look at the log, its open or a read of it.
    #[error(transparent)]
    Storage(#[from] StorageError),
}
```

`missing_attempt` is a private function of `error.rs`, as `accepted_version` is: it gives `no attempt 4` for `Some(4)` and `no attempt` for `None`. So the two messages are `the step fetch of the run 2026-12-10T03-00-00Z_0000 has no attempt 4` and `the step fetch of the run 2026-12-10T03-00-00Z_0000 has no attempt`.

Every `path` is the text that the layout gives: for a log it is `RunStore::attempt_files(run, step, number).log_file`, and for the step state it is `RunStore::step_files(run, step).dir` followed by `/state.json`.

The codes of 013 that 151 gives for them are in section 12, note N3. The store names no code.

## 6. How one call reads

This section defines the words that the statements of section 7 use. Offsets are counted in bytes from the start of the file, from 0.

1. **The state.** The step state of the run and the command of the request is read, as `RunStore::step_state` reads it.
2. **The attempt.** One element of `attempts` is chosen (statement AT2). Its `number` is *the attempt*, and the *log path* is `attempt_files(run, step, number).log_file`.
3. **The look.** The log path is looked at without following a link.
4. **The open.** The file is opened for reading, once. Its kind and its size are taken from the opened handle. `S` is that size, and *the file* is from here on the first `S` bytes behind the handle. Every later read of the call goes through this handle.
5. **The header.** The first `min(S, 36)` bytes are read. They give the *empty log* (statement FI5), or `LogHeader::decode` gives the header and its length `H`, or the call fails.
6. **The note.** When the header names a note at the position `a`, its place is the offset `N = H + a`. The bytes from `N − 1` on, at most 84 of them, are read; they must hold the line feed before the note and the whole line of the note (statement FI6). `map` is `LogMap::with_gap(H, a, &note)`; without a note it is `LogMap::without_gap(H)`.
7. **Lines.** A *line* is a run of bytes of the file that starts at `H` or directly after a line feed, at an offset of `H` or more, and ends before the next line feed. The bytes after the last line feed of the file are the *fragment*; they are no line. `E` is the offset after the last line feed of the file; it is at least `H`. The *end of the log* is `map.position_of(E)`. The position of a line is `map.position_of` of its offset.
8. **Examining a line.** In this order, and the first that applies decides:
   1. The line starts at `N` and the header names a note: the line is the note. It is offered to the budget as `LogEntry::Gap`, with the position `a`.
   2. The line is longer than `MAX_LINE_LEN` (16 413) bytes: it is *damaged*.
   3. The request has a search text, and the bytes of the line from the offset 29 within the line on do not hold the bytes of the search text as one run: the line is *passed over*. It is not decoded and counted nowhere.
   4. `LogEntry::decode` of the line gives `LogEntry::Line`: it is offered to the budget with its position. Anything else, a refusal or a `LogEntry::Gap`, makes the line *damaged*.
9. **The budget.** One `LogBudget::of(request)` per call. *Offered* means `take`: an entry that it takes is in the answer, and the first entry that it *refuses* ends the examining.
10. **The scan.** The part of the file in which the call looks for line feeds: at most `LOG_SCAN_LIMIT` bytes. Without `after` it is the bytes from `W0 = max(H, S − LOG_SCAN_LIMIT)` to `S`; with `after` it is the bytes from the start offset to `W = min(S, start + LOG_SCAN_LIMIT)`.

The file operations of one call, in their order; each line is one operation of the count of L4, and none is made twice:

| # | Operation | Made when |
| --- | --- | --- |
| 1 | The read of the step state file | Always |
| 2 | The look at the log path | An attempt was chosen |
| 3 | The open of the log path | The look showed a regular file |
| 4 | The read of the header: `min(S, 36)` bytes at the offset 0 | `S` is not 0 |
| 5 | The read of the note: `min(S − N + 1, 84)` bytes at the offset `N − 1` | The header names a note and `N < S` |
| 6 | The read of the byte before the start offset: 1 byte at `start − 1` | The request has `after`, `start ≤ S` and `start` is not `H` |
| 7 and on | The pieces of the scan: each at most 65 536 bytes, one after the other, without `after` from `S` backwards and with `after` from the start offset forwards | Until the examining ends or the scan is read |

A piece is read only when the examining has not ended in the pieces before it. Every piece but the last one of a scan has exactly 65 536 bytes.

## 7. Behaviour

In this section `request` is the argument of the call, `run` is the `RunRef` of its `space`, `workflow` and `run_id`, and `step` is its `step`. “The answer” is `LogRead::answer`: what the store returns, also for a cut read. It is the answer of the command `run_log` only when `cut` is `false` (decision D2). A read is *clean* when `cut` is `false` and `damaged` is `DamagedLines::default()`.

### General

- GA1. `read_log` needs no ownership of the run and no earlier call. It reads the log of a run that this store value owns, of a run that another process owns and of a finished run alike.
- GA2. The call is total: for every value of `RunLogRequest` it returns `Ok` or one of the errors of section 5.3, and it never panics. It does not call `RunLogRequest::validate`.
- GA3. Nothing is kept between two calls: no cache, no handle, no position. Two calls with equal requests, with no change of the files between them, give equal results.
- GA4. The call reads no clock and waits for nothing: not for output, not for a file to appear, and it tries nothing a second time (013, B20).
- GA5. The call creates, writes, renames and removes nothing, and it takes no lock. Whatever it returns, every entry below the data root has the same kind and the same bytes after the call as before it.
- GA6. Only `request.space`, `request.workflow`, `request.run_id`, `request.step` and the number of the chosen attempt reach a path, through the layout module (L3). The search text, the position and the limits never do.
- GA7. No error and no field of `LogRead` but the entries of the answer holds a byte of the log file, and nothing holds the search text (decision D11).

### The attempt (013, B12 and B13)

- AT1. The step state is read first. When nothing is at its place, the call fails with `NoStepState { path }`. When `RunStore::step_state` would fail for `run` and `step`, the call fails with `State` holding that same error. The run state, the run context and the step result are not read.
- AT2. With `request.attempt` equal to `Some(n)`, the chosen element is the last element of `attempts` whose `number` is `n`. With `None` it is the last element of `attempts`. When there is no such element, the call fails with `NoAttempt { run, step, attempt: request.attempt }`: for the number 0, for a number that the command does not have, and for a command without attempts, whatever its status is. The store does not follow `reused_from`.
- AT3. `answer.attempt` is the `number` of the chosen element, and `answer.ended` is `true` exactly when that element has an `ended_at`. Nothing else of the step state is used.
- AT4. `request.after` without `request.attempt` is a position in the log of the last attempt (decision D14).

### The file (013, B13)

- FI1. The look follows no link. Nothing at the log path: the log is *missing*. A regular file: it is opened. Anything else, a folder, a link (also one that leads to a log), a named pipe, a socket or a device: the call fails with `NotAFile { path }`, and the entry is never opened.
- FI2. When nothing is at the path at the open, the log is *missing*, as if the look had found nothing. When the opened handle is not one of a regular file, the call fails with `NotAFile { path }`. An entry that is exchanged between the look and the open is otherwise not noticed (assumption A6).
- FI3. A missing log is the *empty log* while the attempt has not ended (`answer.ended` is `false`). After the attempt has ended the call fails with `NoLog { path }`. A file named `.attempt-<n>.log.tmp`, under which the wrapper writes a log before it has its name, is never looked at: while only it exists, the log is missing.
- FI4. The *empty log* has one position, 0. With `request.after` absent or equal to 0 the answer has no entries, `next` equal to 0 and `more` equal to `false`, and the read is clean. With any other `after` the call fails with `NotAPosition { path, after }`. The search text and the limits change nothing of it.
- FI5. When the first `min(S, 36)` bytes of the file hold no line feed and `S` is below 36, the file is a log whose header is not written yet (015, F7.1): it is the empty log, whatever its bytes are, also for `S` equal to 0. Otherwise the bytes are given to `LogHeader::decode`. `Malformed` fails the call with `NotALog { path }`, and `Unsupported { source }` with `Unsupported { path, source }`.
- FI6. A note that the header names at the position `a` is at its place when all of this holds: `N = H + a` is computed without overflow and is below `S`; the byte at `N − 1` is a line feed; a line feed is among the at most 83 bytes from `N` on that the file holds; and `LogEntry::decode` of the bytes from `N` up to that line feed gives `LogEntry::Gap`. Otherwise the call fails with `NoNote { path, at: a }`. This also answers a header that names a note beyond the end of the file (015, design review 2, finding 3).
- FI7. A file that holds its header and nothing else, or its header and a fragment, is a log without entries: with `after` absent or 0 the answer has no entries and `next` 0. It differs from the empty log of FI4 in nothing that a caller sees.

### The tail: without `after` (013, B14)

- TL1. When the scan holds no line feed: if `W0` is `H`, the log has no entries, and the answer has none, with `next` equal to `map.position_of(H)`, which is 0; otherwise the call fails with `NoLineEnd { path }`.
- TL2. Otherwise `E` is the offset after the last line feed of the scan. The lines *within the scan* are all lines of the file when `W0` is `H`, and otherwise the lines that start after a line feed at the offset `W0` or later.
- TL3. The lines within the scan are examined from the last one to the first one, until the budget refuses an entry or no line is left. The answer holds the entries that the budget took, in the order of the log.
- TL4. `answer.next` is the end of the log, `map.position_of(E)`, and `answer.more` is `false`, in every case.
- TL5. `cut` is `true` exactly when no line was left, the budget refused nothing, and `W0` is above `H`.
- TL6. The fragment is in no answer and moves no position (015, F4).

### From a position on: with `after` (013, B15 and B16)

- FW1. The start offset is `start = map.offset_of(after)`. `after` is a position of the log exactly when `start` is at most `S` and either `start` is `H` or the byte at `start − 1` is a line feed. Otherwise the call fails with `NotAPosition { path, after }`. So the position of every line, damaged or not, the position of the note, every position inside the dropped middle and the end of the log are positions of the log; a position inside an entry, inside the fragment or beyond the end is not.
- FW2. The lines within the scan are the lines that start at `start` or later and whose line feed is before `W`. They are examined from the first one to the last one, until the budget refuses an entry or no line is left. The answer holds the entries that the budget took, in the order of the log.
- FW3. When the budget refused the entry of a line: `answer.next` is the position of that line, `answer.more` is `true` and `cut` is `false`.
- FW4. When no line was left and `W` is `S`: `answer.next` is the end of the log, `answer.more` is `false` and `cut` is `false`.
- FW5. When no line was left and `W` is below `S`: with `o` the offset after the last line within the scan, if `o` is above `start`, `answer.next` is `map.position_of(o)`, `answer.more` is `true` and `cut` is `true`; if no line is within the scan, the call fails with `NoLineEnd { path }`.
- FW6. `answer.next` is never below `after`. For a position inside the dropped middle the first line examined is the note, which the budget always takes, so the answer starts with the note at the position `a`, below `after` (013, B18).
- FW7. A call with `after` equal to the `next` of an answer of the same attempt, on the same version of the file or on a later one, is never refused with `NotAPosition` (015, F8.2), and the entries of the two answers follow each other without a line of output between them or in both (015, F8.3; 013, B19).

### The search (013, B17)

- SR1. `request.search` equal to `None` or to the empty text is no search.
- SR2. With a search text, a line is offered only when the bytes of its text hold the bytes of the search text as one run, byte for byte: step 3 of the examining. The case of letters counts, nothing is treated as a pattern, and no form of a character is made equal to another. A line that lies in two pieces of the scan is searched as one line: where a piece ends changes nothing of what is found.
- SR3. The time, the marker and the separator of a line are not searched: a search for `out` finds only lines whose text holds `out`.
- SR4. A text that lies across two entries of one long line is not found: no entries are joined.
- SR5. Lines that do not hold the text count against no limit of the request. They count against the scan: a search can be cut with few entries or none.
- SR6. The note is offered whenever the read passes it, with a search too (step 1 of the examining). An answer of a search can hold the note alone.
- SR7. The order, `next`, `more` and `cut` are as TL1 to TL5 say without `after`, and as FW1 to FW5 say with it.
- SR8. The file holds the text after the wrapper has masked it (015, F6.8). The store adds nothing to the mask and takes nothing from it: it returns and searches the bytes of the file. A search for a value that was masked finds nothing, and a search for `***` finds the lines in which a value was masked.
- SR9. The cost of a search has a bound for every search text. A search text of more than `MAX_TEXT_LEN` (16 384) bytes is held by no line, because a line that reaches step 3 of the examining has at most that many bytes of text: with such a search text every line that reaches step 3 is passed over, and none need be compared with it. A line that is too long is damaged before that, in step 2, and the note is offered as always (SR6). For every other search text, the search of one line takes time in proportion to the bytes of the line plus the bytes of the search text, and not to their product: the text is not compared anew at every offset of the line. The standard library has such a search for a `str`, and no dependency is needed (CR2). A line need not be UTF-8 to be searched (case 55): the search text is UTF-8, so within a line it can only lie inside one run of valid UTF-8, and a run that is shorter than the search text need not be searched. The cost is checked by reading (case 96); no test measures time.

### Positions and entries (013, B18)

- PO1. Every entry of an answer carries `map.position_of` of the offset of its line. The note carries the position that the header names.
- PO2. An entry is returned as `LogEntry::decode` gives it: nothing of the text is trimmed or changed, a carriage return at its end stays, and `continued` is as in the file. The first entry of an answer may have `continued` set.
- PO3. The entries of one answer are in the order of the file. No line of the file between the first and the last entry of an answer is left out, except a damaged line and, with a search, a line that does not hold the text.

### Damaged lines (decision D10)

- DL1. A line is damaged when it is longer than 16 413 bytes, when `LogEntry::decode` refuses it, or when it decodes to a note and does not start at `N`. An empty line and a line that is not UTF-8 are among them.
- DL2. A damaged line is in no answer, is not offered to the budget and never fails the call. Every damaged line that the call examines adds 1 to `damaged.count`, and `damaged.first` is the least position among them.
- DL3. A damaged line keeps its place in the positions: the line after a damaged line of `n` bytes, with its line feed, at the position `p` has the position `p + n`. The position of a damaged line is a position of the log (FW1).
- DL4. The count is of the lines that this call examined. A line after the entry that the budget refused, a line outside the scan, and, with a search, a line of at most 16 413 bytes that does not hold the text are not counted.

### The scan (decision D8)

- SC1. One call reads at most `LOG_SCAN_LIMIT` bytes of the file in the pieces of operation 7, and at most 36 + 84 + 1 bytes before them.
- SC2. A log whose file has at most `H + LOG_SCAN_LIMIT` bytes is never cut and never gives `NoLineEnd`.
- SC3. A cut read forwards loses nothing: a caller that sends `answer.next` as `after` while `answer.more` is `true` gets every entry of the log from its first position on, once and in order, whatever `cut` was on the way.
- SC4. A cut read without `after` holds the last entries of the scan and not of the log: entries before `W0` were not looked at.

### While the log is written (013, B19; 015, F8)

- VR1. One call opens the log file once. Everything it reads of the log, it reads through that handle.
- VR2. Bytes that are appended to the file after the open are not in the answer, and `answer.next` is the end of the log in the first `S` bytes.
- VR3. A file that takes the place of the log after the open, by a rename, is not seen by the call: the answer is the one of the file that was opened, in every field.
- VR4. When a read through the handle gives fewer bytes than the size `S` allows, because something made the file shorter, the call fails with `Storage(StorageError::Read { path, source })`, and the kind of `source` is `UnexpectedEof`.
- VR5. A later call opens the file anew and sees the same version or a later one. What a caller carries from one call to the next is the attempt and a position, and nothing else.

### Errors and the storage

- ER1. A failure of the look is `Storage(StorageError::Inspect { path, source })`; a failure of the open or of a read of the log is `Storage(StorageError::Read { path, source })`. `path` is the log path. No permission is such a failure.
- ER2. A failure while the step state is read is `State(ReadStateError::Storage(..))`, as AT1 says.
- ER3. The checks come in the order of section 6: an error of an earlier step is returned without a later step being made. In particular a request for an attempt that does not exist touches no log file, and `NotAPosition` for a position beyond the size of the file is returned without a read of a piece.
- ER4. The messages are those of section 5.3. A message starts in lower case and has no full stop at its end.

### The thread

- TH1. On a Tokio runtime, operations 2 and later run in one task that `blocking::off_thread` starts with `spawn_blocking`, with file helpers of its own; operation 1 and the choice of the attempt run on the calling thread, before it. Outside a runtime everything runs in place, and the future is ready at its first poll.
- TH2. When that task does not finish, the call fails with `Worker { source }`.
- TH3. A future that is dropped leaves its task to end on its thread. The task holds no reference to the store, and it ends after at most the reads of SC1.
- TH4. The result is the same on a runtime and outside one.

### Bounds and cost

- BD1. A tail without a search, of a log without damaged lines whose fragment is shorter than one entry, reads in its pieces fewer bytes than the entries of its answer have in the file, plus 2 × 16 414, plus 65 536. That does not depend on the size of the file: with the default limits it is under 360 508 bytes.
- BD2. One call holds in memory, beside its answer: one piece of 65 536 bytes, at most two copies of one line of at most 16 414 bytes, and the copy of the search text that the task of TH1 needs. That copy is made only of a search text of at most 16 384 bytes: a longer one is in no line (SR9), and the task is told that and nothing of the text. The answer holds at most `MAX_LOG_LIMIT` (1 000) entries and at most `MAX_LOG_BYTES` (1 048 576) bytes of log, or one entry alone when the first one is larger. That is under 2 MiB for one call, whatever the request holds.
- BD3. The number of file operations of one call is at most 6 + ⌈`LOG_SCAN_LIMIT` / 65 536⌉ = 1 030.
- BD4. Between two calls the store holds nothing of this task (GA3), so the idle daemon of the lightness budget is not changed by it.

### Workspace

- CR1. No public item of 110, 111 and 114 changes, and no statement of their specifications but the sentences of L2 and L4 that section 4 gives. `src/file/workflows.rs`, `src/file/history.rs` and `src/file/layout.rs` are not edited.
- CR2. No dependency is added to any manifest, and `Cargo.lock` does not change.
- CR3. `off_thread` is the only way of the crate to hand work to a thread: this task adds no second one.

## 8. Examples

The files E1 to E4 and the entries e1 to e7, g3 and g4 are those of section 7 of the 015 specification, byte for byte. An entry is written with its position, as `e4@131`.

| File | Bytes | `H` | Lines and their positions | End of the log |
| --- | --- | --- | --- | --- |
| E1 | 142 | 11 | `e1@0`, `e2@45`, `e3@97` | 131 |
| E2 | 225 | 11 | `e1@0`, `e2@45`, `e3@97`, `e4@131`, `e5@176` | 214 |
| E3 | 222 | 18 | `e1@0`, `g3@45`, `e4@131`, `e5@176`, `e6@214` | 244 |
| E4 | 211 | 18 | `e1@0`, `g4@45`, `e5@176`, `e6@214`, `e7@244` | 277 |

Every read of this table is clean. A request is written by its members that are not `None`.

| # | File | Request | Entries | `next` | `more` |
| --- | --- | --- | --- | --- | --- |
| X1 | E2 | none | `e1@0`, `e2@45`, `e3@97`, `e4@131`, `e5@176` | 214 | false |
| X2 | E2 | `limit` 2 | `e4@131`, `e5@176` | 214 | false |
| X3 | E2 | `max_bytes` 82 | `e5@176` | 214 | false |
| X4 | E2 | `max_bytes` 83 | `e4@131`, `e5@176` | 214 | false |
| X5 | E2 | `after` 0, `limit` 2 | `e1@0`, `e2@45` | 97 | true |
| X6 | E2 | `after` 97 | `e3@97`, `e4@131`, `e5@176` | 214 | false |
| X7 | E2 | `after` 214 | none | 214 | false |
| X8 | E2 | `search` `page` | `e1@0`, `e4@131` | 214 | false |
| X9 | E2 | `after` 0, `search` `page`, `limit` 1 | `e1@0` | 131 | true |
| X10 | E3 | none | `e1@0`, `g3@45`, `e4@131`, `e5@176`, `e6@214` | 244 | false |
| X11 | E3 | `limit` 3 | `e4@131`, `e5@176`, `e6@214` | 244 | false |
| X12 | E3 | `after` 97 | `g3@45`, `e4@131`, `e5@176`, `e6@214` | 244 | false |
| X13 | E3 | `after` 131 | `e4@131`, `e5@176`, `e6@214` | 244 | false |
| X14 | E3 | `after` 0, `limit` 2 | `e1@0`, `g3@45` | 131 | true |
| X15 | E3 | `search` `bye` | `g3@45` | 244 | false |
| X16 | E4 | `after` 131 | `g4@45`, `e5@176`, `e6@214`, `e7@244` | 277 | false |

X3 and X4: e5 has 38 bytes and e4 has 45, so both fit in 83 bytes and not in 82. X9: the budget refuses e4, the second line that holds the text, so `next` is its position; e2 and e3 were passed over and counted against nothing. X12: 97 lies inside the dropped middle of E3, so the answer starts with the note, below `after`. X13: 131 is the position after the note, so the note is not returned. X15: no line holds the text, and the read passed the note.

With `after`, these positions are refused with `NotAPosition`: 1, 44, 46 and 215 in E2; 44, 132 and 245 in E3.

A follower over a drop of the middle. A client reads E2 with `after` 0 and `limit` 3 and gets `e1@0`, `e2@45`, `e3@97`, `next` 131, `more` true. The wrapper replaces the file by E4. The client reads with `after` 131 and gets X16: the note, because e4 at its position was dropped, and then e5 to e7. No line came twice.

A scan of 100 bytes, to show a cut on a small file (the unit tests can set the bound of the private reading function; `LOG_SCAN_LIMIT` itself is a constant):

| # | File | Request | Entries | `next` | `more` | `cut` |
| --- | --- | --- | --- | --- | --- | --- |
| S1 | E2 | `after` 0 | `e1@0`, `e2@45` | 97 | true | true |
| S2 | E2 | `after` 97 | `e3@97`, `e4@131` | 176 | true | true |
| S3 | E2 | `after` 176 | `e5@176` | 214 | false | false |
| S4 | E2 | none | `e4@131`, `e5@176` | 214 | false | true |
| S5 | E2 | `limit` 1 | `e5@176` | 214 | false | false |
| S6 | E2 | `after` 0, `search` `retry` | none | 97 | true | true |
| S7 | E2 | `search` `page` | `e4@131` | 214 | false | true |

S1: the scan is the offsets 11 to 111; the line feeds of e1 and e2 are at 55 and 107, and that of e3 at 141 is outside. S4: `W0` is 125; the line feeds at 141, 186 and 224 are in the scan, so e4 and e5 are within it, and e3, whose line starts before 125, is not. S5: the budget refused e4, so nothing was cut. S7: e1 holds the text and lies before the scan.

## 9. How it is tested

`test-cases.md` lists the cases. The acceptance tests are a new target, `tests/acceptance/tests/state_logs/`, written from this specification through the public interface: they make runs and step states through `RunStore`, write log files by hand at `AttemptFiles::log_file` with the encoders of `pero_contracts::step_log`, and in one case with `LogFile` and `LogEncoder` of `pero-wrapper`. The target needs no line in `tests/acceptance/Cargo.toml`. What cannot be staged from outside one call, a change of the file between two of its operations and a refusal of the storage, is a unit test with the switch and the action of L4. The three tests that 015 asks of this task (design review 2, finding 2) are: a request whose file is replaced between two of its reads, the cases 72 to 74, of kind U because the moment lies inside one call; a file without its header, empty and with a part of it, case 19; and a position taken before a drop of the middle, the cases 43 to 45. A search text that lies across the end of a piece of the scan (SR2) is held three times: forwards and from the end on the large file of the cases 59 and 60, and on a file of 10 MB in unit case 81.

No test changes permissions, sleeps, uses the network or reads a clock.

## 10. Work of the developer beyond the reading

From the backlog of 114 (`tasks/114-state-history/code-review-1.md`, the four P3 findings). The first three are changes of unit tests in `crates/pero-state/`; none touches a frozen test or a statement of the 114 specification.

1. **Finding 1.** In `src/file/history/tests.rs`, the test `a_document_that_is_gone_at_the_read_is_taken_as_nothing_there` uses the action of D16: the document is there at the look and is removed by the action directly before the read, so the read is made and finds nothing. What the test expects of the listing stays what it expects today.
2. **Finding 2.** (a) In the same file, case 53 fails, with `panic!`, when `pero_platform::Platform::current()` is Linux and the file system refuses a name that is not UTF-8; on another system it writes its line that it did not run with `writeln!` to `std::io::stderr()`, which a passing test does not hide, and returns. (b) The conversion of a name inside `Io::each_entry` becomes a private function of `src/file/io.rs` that takes the name of an entry, with no change of what `each_entry` does, and one unit test hands it the names of the bytes `FF 78` and `2E FF` and expects U+FFFD followed by `x`, and a dot followed by U+FFFD. The code reviewer checks by reading that `each_entry` calls that function. The first verdict of case 53 itself is still the Linux check of the pull request. Item (a) is what code review 1 of 114 asked for, and it narrows one sentence of case 53 in `tasks/114-state-history/test-cases.md`, “The test ends without a verdict when the file system refuses such a name”: on Linux the test now fails there. The code reviewer holds the developer to this item and not to that sentence. Case 53 is a kind U case of 114, so no frozen test and no statement of the 114 specification changes.
3. **Finding 3.** In the same file, `the_page_is_the_same_on_a_runtime_and_outside_one` builds a `tokio::runtime::LocalRuntime` by hand in place of the current-thread runtime. The unit tests of this task that need a runtime do the same or use `#[tokio::test(flavor = "local")]`.
4. **Finding 4** is closed by this design (section 3) and is no work of the developer.

The findings 2 and 3 of code review 1 of 111 (mutant M21, the walks of case 79) do not touch this task: they are about the count of surviving versions in `src/file/workflows.rs` and its tests, and this task reads no file of a workflow. They stay in the backlog.

## 11. Files this task may touch

The developer:

- `crates/pero-state/src/lib.rs`
- `crates/pero-state/src/error.rs`
- `crates/pero-state/src/log_store.rs` (new)
- `crates/pero-state/src/file.rs`
- `crates/pero-state/src/file/logs.rs` (new) and `crates/pero-state/src/file/logs/tests.rs` (new)
- `crates/pero-state/src/file/io.rs`
- `crates/pero-state/src/file/blocking.rs`: the comment at its head only
- `crates/pero-state/src/file/history/tests.rs`: the three tests of section 10 only
- `tasks/112-state-logs/notes.md`, and its own entries under `## 112-state-logs` in `docs/open-questions.md`

Not edited: `crates/pero-state/Cargo.toml`, `Cargo.lock`, `src/store.rs`, `src/workflow_store.rs`, `src/history_store.rs`, `src/file/layout.rs`, `src/file/history.rs`, `src/file/workflows.rs` and its tests, and everything outside the crate.

The acceptance test author: new files under `tests/acceptance/tests/state_logs/` only.

## 12. Split and notes for other tasks

### Split

The task stays one pull request: one trait with one method, one reading module, two file helpers and one error enum.

### Rulings of design review 1

Design review 1 ruled on four things that iteration 1 had left open or had proposed. They are written here as they were ruled; the parts below and section 13 follow them.

- **A1, the bound of 64 MiB: keep it.** What is left for the person is the ceiling that follows from it: the cap of a log can then never be set above 64 MiB (note N13). The other choice, no bound, stays sound if the cap of 123 is taken for the one bound of the product.
- **A5, links: not a new question.** It is the third instance of A5 of 114, the one rule of the crate on links, which is owed to the person since 114 and which 113 needs before it removes folders. What this task does is safe with either rule.
- **No task 022.** The contracts task `021-contracts-run-list-next`, which the board holds, is widened by the forward half of the cut read; a cut read from the end is never sent. “Contracts” below has the text.
- **`115-state-log-open`** stays in the backlog at P3 and depends on 135 alone. “Proposed task” below has the text.

### Contracts

This task proposes no contracts task of its own. `021-contracts-run-list-next` (from assumption A2 of 114; it depends on 013, and 151 depends on it) is widened by design review 1 of this task, in its finding 1 and its section 4, and the main session has written that on the board. Each half of 021 rests on its own assumption, A2 of 114 and A1 of this task, and is dropped alone if the person refuses it.

- **What 021 gets from this task.** One sentence of B15 of 013 and the comments of `RunLogResponse::more` and `RunLogResponse::next`, so that an answer with `after` may end at a bound of the daemon, with `more` true and a `next` to go on from, with entries or without. That is the shape of the reworded B11: no type, no member and no byte of the wire format changes, and a client that follows `next` while `more` is true needs no change. B14 and B17 stay as they are, so the answer of a cut read from the end is never sent. Three points for the designer of 021. The comment of `more` says today “a limit ended the answer”. The last sentence of B17 sends a search with `after` to B15 for `next` and `more`, so that design says whether its words “until the budget refuses an entry or the log ends” follow the reworded B15 without a change. And whether anything publishes the schema of the answer type, whose descriptions the two comments are, is to be looked up (114, design review 2, finding 11). A member that tells a client “only the last 64 MiB were searched” would change a type; it is worth a task only if the person wants caps above the bound (A1).
- **The order.** 112 first, and it does not wait: it changes no contract, and nothing of it reaches the wire. 021 starts after this design is approved, so that its forward half rests on an approved text. The design of 151 waits for 021.
- **Until B15 is reworded, and for good for what 021 leaves as it is.** No command sends the answer of a cut read while B14, B15 and B17 read as they do. They are rules for the answer of the command and have no exception, and the `answer` of a cut read departs from their letter. Read forwards, it has `more` true and a `next` that is not the end of the log although no entry was refused, also with no entry at all (S1 and S6; case 59). Read from the end, it holds the last entries of the last 64 MiB and not of the log, with a search and without one (S4 and S7; the cases 60 and 79). The store may return such a read, because it says `cut` beside it; `LogRead::answer` is the answer of the command only when `cut` is `false` (D2). Note N5 says what 151 does in its place. Whether the forward half of 021 is built or dropped changes nothing of the store, of its statements and of its cases; only a refusal of the bound itself would (A1).
- **How often.** With the cap of 123 at or below the bound (N13), no log that the wrapper wrote is ever cut: a cut read is then met only on damage and on a file that somebody else put at the place of a log. That is the difference to the cut page of 114, which is seen in ordinary use. Until 123 is merged a log has no cap, and a search of a log above 64 MiB can be cut.

### Proposed task, for the main session

- **`115-state-log-open` (State store; depends on 135 alone; for the backlog at P3, nothing waits for it).** From assumption A6. When `pero-platform` has the open for reading that never waits, with the kind, the mode and the size taken from the opened file, which is 135 as the board has it, the helper *open* of this crate uses it and the look of FI1 goes. An open that follows no link is in no task today: 018 changes the mode of the socket file without following a link and opens nothing, and the secrets file of 132 and the scan of 134 follow links. So “follows no link” is asked of the design of 135, as an option of its open, or 115 gets a platform part of its own. It changes the table of file operations of section 6, so it goes through specification review. The window that it closes is the one of 132: only the user of the daemon can use it, and a step already runs as that user.

### Notes for other tasks

- N1. **151, the command.** Call `request.validate()` and the access check before the store, and give the store the request as it came. When `cut` is `false`, the answer of the command is `LogRead::answer`, as it is. A cut read is note N5.
- N2. **151, the three ways of reading.** The tail is a request without `after`; a search is one with `search`; following is a request with `attempt` and `after`, first with the `attempt` and the `next` of a tail and then with the `next` of each answer. The daemon never waits: the client asks again, every one to two seconds (concept), and has the whole log when an answer has `ended` true and `more` false. When a newer attempt starts, the log of the old one ends in that way, and the client reads the new attempt from the position 0.
- N3. **151, the codes.** `NoStepState`, `NoAttempt` and `NoLog` are `not_found`. `NotAPosition` is `invalid`. Every other error is `internal`. The paths in the errors are for the daemon’s log, not for an answer: only the daemon knows the layout.
- N4. **151, the daemon’s log.** When `damaged.count` is not 0, log one line at the level `warn` with the run, the step, the attempt, the count and `damaged.first`. Never log the search text: a user may type a value there that must not be in a log.
- N5. **151, a cut read.** The `answer` of a cut read is not sent while B14, B15 and B17 of 013 read as they do (“Contracts” above). Design for it as for something rare that still has to work: once 123 is merged, N13 keeps every log of the wrapper below the bound, and until then a search of a log above 64 MiB can be cut.
  1. *With `after`.* Until 021 has reworded B15, and for good if that half of 021 is dropped, 151 keeps B15 itself. While a read is cut, it calls the store again with `after` set to `answer.next` and with the `attempt` of the request, and joins the answers under one budget of its own, up to a bound of its own on the reads of one command; beyond that bound it answers `internal`. The budget has to be its own, because the store starts a new `LogBudget` with every call: every entry carries its position, so 151 can offer the entries of each answer, in order, to one `LogBudget::of(&request)` and end at the first that it refuses, with `next` the position of that entry and `more` true. When it refuses none, `next` and `more` are those of the last answer, which is not cut. Once 021 is merged, a cut read with `after` is sent as it is: a client that follows `next` while `more` is true loses nothing (SC3).
  2. *Without `after`.* Never sent, also after 021: B14 and B17 stay as they are, and such an answer holds the last entries of the last 64 MiB only (SC4). 151 answers from forward reads, which needs no change of the store: it reads forwards from the position 0 of the attempt that the cut answer names, with the same search, and keeps the last entries, those that one budget takes from the last one backwards. Every call is bounded. It does so within the same bound of its own, or it answers `internal`.
  3. An answer that is joined from several calls is read through more than one open of the file, while B19 of 013 and F8.1 of 015 speak of one version of the file and of one handle for one request. Between two calls of a join the file can have grown; the joined answer is then the one that the later version gives, because a log only grows (015, F7.2). A join begins only at a file above the bound, and the one thing that replaces a log is the writer of 123 when it drops the middle; while N13 holds, the file of that writer is never above the bound, so a log that is joined is not replaced on the way. The design of 151 says how it stands to the two statements; answering `internal` for every cut read is the choice that needs no argument. For `ended`, the answer of the first call keeps the order of B13 for the whole join: its step state was read before every read of the log.
  4. Log a cut read at the level `warn`, with the run, the step and the attempt, as a damaged line is logged (N4).
- N6. **151, the size of an answer.** The store bounds the bytes of log in an answer with `LogBudget`. The JSON of an answer is bounded by L7 of 013, and that is 151’s to hold.
- N7. **151 and 161, a step that reuses an earlier run.** A step with the status `reused` has no attempt in this run, so its log is `not_found`. Its log is the one of the run that `reused_from` names; the store does not follow it.
- N8. **161, the log page.** It reads through the API as N2 says. What 015 tells 161 about entries holds: a note can come with a position below the one that was sent, a position is no key, and a text can hold control characters.
- N9. **200, the end time of an attempt.** `ended` of an answer comes from `Attempt::ended_at` alone (AT3), and a client takes `ended` true with `more` false for the whole log. So write the end time of an attempt into the step state only when its log can no longer grow: when its result file is there (121, H5) or when its wrapper process is gone.
- N10. **200, the path.** The log of an attempt is read at `AttemptFiles::log_file` of the attempt number in the step state, and nowhere else. Write the step state with the new attempt before the wrapper is started: until then a request for that attempt is `not_found`, and from then on a log that is not there yet is an empty log.
- N11. **220.** Nothing of the preflight check is a step log, and `read_log` reads only `attempt-<n>.log` of a run. If the output of a probe is to be kept and read, that needs a place in the layout and a task of its own.
- N12. **113 and 230, removing while a read is under way.** Remove a log as a whole file and never cut into one (015, F7.5). A call that has opened a log finishes with the bytes of the file it opened, also when the file is removed meanwhile; the next call finds the log missing. A call never returns bytes of another file than the one at the log path when it opened it. Removing the step state before the log gives `NoStepState`, the other order gives `NoLog`: both are `not_found`. A run folder that is renamed away first gives `NoStepState`.
- N13. **123.** Keep the cap, and the largest cap that a configuration may set, at or below `LOG_SCAN_LIMIT`, so that the file of a capped log has at most `H + LOG_SCAN_LIMIT` bytes and is never cut (SC2). That is a ceiling on a setting of the product, and it follows from assumption A1: while the bound stands, the cap of a log can never be set above 64 MiB. The concept names 50 MB as an example of the cap. The replacement must keep F7.4 of 015 with damaged lines too: every byte between the kept parts is counted in the note, whatever the lines are (DL3).
- N14. **019 and 123, a log that the wrapper gave up.** Such a log ends with a fragment or with a whole entry. The store reads it as every log: the fragment is in no answer, and nothing in `LogRead` tells it from a complete log. That is the member of 019.
- N15. **300 and 301.** A blocking thread that read a log is the runtime’s, and it goes when the runtime lets idle threads go. The store keeps nothing (BD4). While a call runs it holds under 2 MiB (BD2) and one blocking thread, for at most the reads of SC1, also when its future was dropped (TH3). So the number of blocking threads of the runtime is the bound on a burst of log requests. Section 12 of the 114 specification names the two settings of the runtime builder for it, `max_blocking_threads` and `thread_keep_alive`.

## 13. Assumptions

Each is an entry of `docs/open-questions.md`, section `## 112-state-logs`, with the same number.

- A1, **for the person.** One call reads at most 64 MiB of a log (decision D8). A read that stops there is *cut*, and the store says so beside its answer. Design review 1 says: keep the bound. The `answer` of a cut read departs from the letter of 013. Read forwards, it departs from B15, whose answer has `more` false and the end of the log as `next` when no entry was refused, and from the sentence of B17 that follows B15. Read from the end, it departs from B14, with a search and without one, because it holds the last entries of the last 64 MiB and not of the log, and from the sentence of B17 about a search that stops at the start of the log. So no command sends it (D2, N5), and the contracts task 021 is widened by the forward half alone (section 12, “Contracts”). **What the bound costs:** the cap of a log, and the largest cap that a configuration may set, can never be above 64 MiB (N13). That ceiling on a setting of the product is the question that is really the person’s; the concept names 50 MB as an example of the cap. **What the bound never touches:** with that ceiling, and once 123 is merged, no log that the wrapper wrote is ever cut. The bound then acts on damage and on a file that somebody else put at the place of a log, and that is the difference to the cut page of 114, which is seen in ordinary use. **The other choice** is no bound, with the cap of 123 taken for the one bound of the product: a call then reads a file of any size, B14, B15 and B17 hold by the letter, the forward half of 021 is dropped, and `LOG_SCAN_LIMIT`, `cut`, `NoLineEnd` and the statements SC1 to SC4, TL5 and FW5 go, which is a change of this specification.
- A2. The store takes the request of 013 as its query and is total on it (decisions D1 and D14).
- A3. A damaged line is passed over and counted beside the answer; a client is not told (decision D10).
- A4. A file of fewer than 36 bytes without a line feed is an empty log, whatever its bytes are (FI5), by the letter of F7.1 of 015.
- A5. A link at the place of a log is an error, and a link at a folder on the way is followed (decision D12). Within one call a link at `state.json` is followed too, by the rule of 110, and a link at the log beside it is not. This is no new question for the person: it is the third instance of the one that A5 of 114 asks, the one rule of the crate on links below the data root, which 113 needs before it removes folders. 110 and 111 follow every link, the listing of 114 follows none, and the log follows all but the last. What this task does is safe with either rule: a link below the data root can be placed only by the user of the daemon, and a step already runs as that user and reads what the daemon reads. Design review 1 gives its word on the rule in its section 3: the store never follows a link at an entry whose bytes it returns, whose names it lists or which it removes, and leaves the folders above to the system. 112 and 114 already keep that.
- A6. Between the look and the open an entry can be exchanged; a named pipe put there in that moment would hold a blocking thread in `open`. Only the user of the daemon can write there. Task 115 is proposed for it, for the backlog; it depends on 135 alone (section 12).
- A7. No error holds a byte of a log file (decision D11), so the bytes that `LogHeaderError::Malformed` shows are dropped.
- A8. A header that names a note which is not at its place fails the call (FI6). A note that is at its place can still spoil the positions: when its `bytes` is near the largest number, `LogMap` saturates and the lines after the note share one position. FW7 cannot hold for such a file, and a client that follows `next` can be given the same entries again. No writer makes such a note, and the store does not look for one.
- A9. `LOG_SCAN_LIMIT` bytes without a line feed, with more of the file beyond them, fail the call (TL1, FW5).
- A10. The step state is read in place and the log on a blocking thread (decision D13), as 114 reads its documents in place and passes over its folders on a thread.
- A11. When two elements of `attempts` have the same number, the last one is read (AT2). A valid step state has no such pair.
- A12. With a search, a line that does not hold the text is not decoded, so a damaged one among them is not counted; a line that is too long is counted in every read that examines it (DL4).
- A13. Without `after`, `cut` is `true` whenever the lines of the scan ran out before the start of the log, also when the budget happens to be full (TL5). When it is full by the count of entries, the answer is exact all the same, and the flag then costs 151 its other way of reading for nothing (N5). Design review 1, finding 9 (d), notes that `cut` could be `false` there. That would change TL5 and one expected value of unit case 79, which the review confirmed by a run, so it stays in the backlog.
- A14. The switch of L4 gets the action before the n-th operation (decision D16).
