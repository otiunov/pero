# 121-wrapper-logs: the wrapper writes the log of an attempt

Design iteration 2. Crate: `pero-wrapper`. Depends on 120-wrapper-run and 015-contracts-log, both merged. What iteration 2 changed is listed in `notes.md`, finding by finding of design review 1.

Task 123-wrapper-log-cap changed statements of this specification when it added the size cap of a log and set the member `log_stop` of the step result. Changed: the last sentence but one of D15; J4; J5; LIM13; A13. The old and the new text of each stand in section 7.1 of `tasks/123-wrapper-log-cap/spec.md`. This file holds the new text, and it holds from the merge of 123. Every statement here that is marked **Interim (123)** ends with that merge, and section 7.2 of that specification lists what else of this file the cap touches.

Task 124-wrapper-links changed how the temporary file of a log is opened: it is always a file that the call creates itself, and what has the temporary name and is no folder is removed first and is never opened, emptied or written. Changed: the first step of G1. The old and the new text stand in section 7.1 of `tasks/124-wrapper-links/spec.md`, and section 7.2 of that specification lists what else of this file the change touches. This file holds the new text, and it holds from the merge of 124.

**Read section 7 first if you are going to run anything of this task.** The wrapper sends signals to process groups. Section 6 of the 120 specification (X1 to X11) binds every session that designs, tests, reviews or changes the wrapper, and section 7 here adds to it.

**Split.** The board line names three things: the capture, the masking and the size cap. This task delivers the first two. The size cap is the task 123-wrapper-log-cap, which is on the board (section 11), so that each part is one pull request that a reviewer can read in one session.

**Interim.** Until 123 is merged a log grows without a limit. Every statement that carries this is marked **Interim (123)**. The interim of 120 (its decision D4, the wait for the shell alone) is not touched: section 10 says what 122 finds here.

References in this text: “120 S6” is statement S6 of `tasks/120-wrapper-run/spec.md`, “015 F6.8” is statement F6.8 of `tasks/015-contracts-log/spec.md`, and so on. A statement without a task number is one of this specification.

## 1. Scope

The board line: “Log capture into one file per attempt with timestamps and stream markers, secret masking, the size cap with head and tail.”

Task 120 left a wrapper that sends the standard output and the standard error of the command to `/dev/null`. This task extends that code in place.

In scope:

- The capture: the wrapper takes the standard output and the standard error of the command through two pipes and writes them to the log file of the attempt, in the format of 015, with the time of the clock and the stream marker on every entry.
- The log file: created before the command is started, also for a command that writes nothing; appended to while the command runs; complete before the step result is written.
- The masking of secret values: which values, how they reach the wrapper process, and the algorithm, in front of the cut into lines and entries (015 F6.8).
- What the wrapper does with a pipe that a process still holds after the shell of the step has ended (120, section 10.1).
- What happens when the log cannot be created or written.
- Four public building blocks without a process, so that the masking and the encoding are tested as pure functions: `Mask`, `MaskStream`, `LogEncoder` and `LogFile` (section 4).

Out of scope:

- **123-wrapper-log-cap (on the board, section 11):** the size cap with head and tail, the drop of the middle, the note. Until then the file has no note and its header never names one.
- **112-state-logs:** reading a log for the API: the tail, the search, following. Section 10 says what a reader can rely on.
- **122-wrapper-grace-group and 017:** the wait after the termination signal that covers every process of the step. This task changes nothing in the stop sequence (120, section 5.5).
- **200 to 203 (run engine):** giving the wrapper the path of the log and the values to mask. The engine stub in `crates/pero` is not changed and keeps compiling; it names no log file, so its steps run as in 120 (decision D1).
- **132 and the secrets of a space:** where secret values come from. This task takes the values as an input.
- **Contracts.** `pero_contracts::state::StepResult` (012) has no member about the log and gets none here (decision D15): the contracts task 019-contracts-step-log-state, on the board, adds one, and 123 sets it (section 11). The format of 015 is used as it is.

## 2. Decisions

Each decision names what it follows from. A decision that the concept does not cover is an assumption: it has a number in section 13 and an entry in `docs/open-questions.md`.

- **D1. Two pipes, and only for a step that has a log file.** The daemon names the log file of the attempt with `StepStart::log_file`. For such a step the standard output and the standard error of the shell are two pipes, one each, so that every entry carries the right marker (concept, “Logs”: “Every line has a timestamp and a stream marker: output or error”). Standard input stays `/dev/null` (120 C2). A step without a log file runs exactly as in 120, with both outputs on `/dev/null`: the 22 frozen acceptance tests of 120 and the engine stub build their steps with the six arguments of `StepStart::new` and name no log, and they must keep passing unchanged (section 8.5). The engine of 200 always names the log (section 10). Assumption A1.
- **D2. The order is: text, mask, cut.** The bytes of one stream are first turned into text (D12), then masked as one run of bytes, then cut into lines and into entries. Masking in front of the cut is 015 F6.8. Turning the bytes into text in front of the mask makes the promise hold for the text that reaches the file: a mask that ran first could let a value through that only comes into being when bytes that are not UTF-8 are replaced. Assumption A2.
- **D3. The time of an entry is the time of the clock when the wrapper read the bytes that completed it.** The wrapper reads the one `pero_contracts::Clock` it was given once after every read from a pipe, and every entry that this read completes carries that time (015 L16, `CLAUDE.md` “Clock”). It never reads the system time, so a test sets the times through `PERO_TEST_CLOCK`. Assumption A3.
- **D4. Entries are written in the order in which the wrapper completes them, at once.** After every read the wrapper appends the entries that the read completed, with one write, before it takes the next read. So the order within a stream is the order of writing, and between the two streams it is the order of reading, which is approximate, as the concept says (“Order is preserved within each stream; between the two streams it is approximate”). A line that has not ended is not written before it ends, fills an entry, or its stream ends: there is no flush on a pause, which would need a second timer and would change nothing in a file at rest. So such a line is bounded in size, at 16 384 bytes (V5), and not in time. A flush after a pause on the clock can be added later without touching a frozen case of this task: the test clock stands between the moves of a test, so no pause ever passes in a case with a real wrapper, and the cases without a process call no method that knows a pause. Assumption A4.
- **D5. One future, no thread.** The capture runs in the one future of `run_wrapper`, next to the stop sequence; the wrapper process starts no thread and no task, and writes the file in place. Code review 2 of 120 (finding 6) showed that the first look for a stop request (120 R5) rests on the wrapper being the only task of its runtime and on a process with one thread. A write of the entries of one read is small, and `CLAUDE.md` asks for a blocking thread only for work that blocks for long.
- **D6. The capture ends when both pipes have ended, or one second on the clock after the shell was collected.** A pipe ends when every process that holds its writing end has ended or closed it. When the shell is collected and a pipe is still open, some other process holds it: one that the command left behind (120 D5), one that left the group, or one that a kill missed. The wrapper then goes on reading for `LOG_DRAIN`, one second, counted on the clock from `ended_at`, and then stops for good. It never waits for a pipe without a bound (120, section 10.1), and it sends no signal because of a pipe: after the collection nothing may be signalled (120 D2). The bound is on the clock, as the deadline and the grace are (120 T6), and not “until a read finds nothing”: Tokio answers “nothing to read” from a readiness it keeps, which can be older than the bytes in the pipe, so that rule could drop the last lines of an ordinary command. With a bound in time the usual case, a pipe that ends, loses nothing. The bound holds whatever the pipe does: a process that writes without a pause keeps a pipe readable for ever, so the wrapper compares the clock with the bound after every read, and not only when it has nothing to read (H3). `ended_at` stays the time at which the shell was collected (120 T5). Assumption A5.
- **D7. The log file is created through a temporary name and one rename, before the command is started, and then only appended to.** The wrapper creates it after its listeners are installed and before it reads `started_at`, also when the command will write nothing (013, design review 2, finding 22: the run log rules assume that every ended attempt has a log). The file gets its header under the name `.` + file name + `.tmp` in the same folder and then the name of the log by one rename, so the name of the log leads at every moment to a file with a complete header, and a file that already has that name is replaced and never cut short (015 F7.1, F7.2; 110, section 12: a temporary name starts with a dot). From then on the wrapper appends whole entries through the same handle (015 F7.2, F7.3); a log is not written through a temporary file at every write (015 A13). Assumption A6.
- **D8. The values to mask travel in the private document.** The daemon gives them with `StepStart::mask`, and they reach the wrapper process in the JSON document on its standard input, which already carries the whole environment of the command with the same values (120, section 4.6). Nothing secret is in the arguments (`CLAUDE.md`, “One binary and the wrapper”), in the environment of the wrapper process or in a file. Assumption A7.
- **D9. Every byte inside an occurrence of a value is removed, and each run of such bytes becomes `***`.** An occurrence is a place where the text of a stream holds the bytes of a value. Occurrences may overlap, touch and lie inside each other; what is masked is their union, so no part of any occurrence reaches the file, and the result does not depend on an order among the values. One replacement stands for one run, however long, so its length says nothing about the value. Assumption A8.
- **D10. Every value that is not empty is masked, however short.** The design rule has no exception (“Secret values never appear in YAML, state files, logs or the archive”), and a wrapper that let a short value through would break it silently. An empty value is ignored: it occurs everywhere and names nothing. A very short value makes a log hard to read, which is a matter for whoever defines the secret; `pero check` may warn about it (section 10). Assumption A9.
- **D11. The mask is a small automaton written in the crate.** All values are searched at once, in one pass, with a state per byte of a value (the method of Aho and Corasick). It needs no table per byte value and keeps its states in flat tables, so its memory is in proportion to the total length of the values, at most 64 bytes for each byte of a value, and the time per byte of output does not grow with the number of values (M9). No package is added: `aho-corasick` is in `Cargo.lock` only as a dependency of others, its streaming interface does not give the union of D9, and the 200 lines here are the heart of a security rule that should be read in one place (`CLAUDE.md`, “Dependencies”; lightness budget).
- **D12. Output is text.** Bytes that are not UTF-8 are replaced by U+FFFD, exactly as `String::from_utf8_lossy` does for the whole stream; `encode_line` of 015 takes a `&str`. Everything else stays as the command wrote it: a carriage return, also in front of a line feed, a NUL byte, tabs and escape sequences (015 L7). A last line without a line feed becomes a complete entry. Assumption A10.
- **D13. A log that cannot be created stops the step before it starts; a log that cannot be written any more does not stop it.** When the log file cannot be created, the wrapper starts no command and writes the result `not_started` with the reason: the result file lives in the same folder, so a command started there would most likely lose its result too, and nothing has happened yet that would be lost. When an append fails while the command runs, for example on a full disk, the wrapper stops writing the log for this attempt, logs one line at the level `warn`, and goes on reading both pipes and throwing the bytes away, so that the command neither blocks nor dies of SIGPIPE. Killing a job that has run for hours because its log could not grow would lose more than the log. The concept is silent on both. What a client cannot see of such a log, and which tasks close that, is in D15. Assumption A11.
- **D14. Nothing is flushed to disk.** As `pero_platform::write_atomic` (014 B8), the wrapper never asks the system to write its buffers out: not for the new file before the rename, not after an append. After a crash of the machine a log can be short or missing; after a crash of the wrapper alone, everything that was appended is in the file (G9). Assumption A12.
- **D15. In this task the step result says nothing about the log.** `StepResult` has no such member, and whether a log has a note is in the header of the log (015 H1). A log whose writing failed is seen in the daemon’s log only (limit LIM13): a run can end `succeeded` with a log that stops in the middle, and only one `warn` line on the standard error that the wrapper inherited from the daemon says so. A client of the API, which is how an agent investigates, cannot tell that log from a complete one. This crate cannot close that: 015 has no entry for it, nothing may be appended behind a torn write, and `StepResult` has no member. It needs an append to fail and the write of the result in the same folder to succeed, so it is rare. The contracts task 019-contracts-step-log-state, which is on the board, adds an optional member of `StepResult` that the wrapper sets when it gave up the log, and 123-wrapper-log-cap, which depends on 019 and changes the same code, sets it (section 11). With both merged, the result file says it and the daemon reads it; for a client of the API the gap stays until 024-contracts-attempt-log-stop is merged and the engine copies the member into the step state (019, section 3 and assumption A4). (Text of 123: this sentence. It read “Until both are merged the gap stays.”) Assumption A13.
- **D16. The size cap is a task of its own.** See section 11. Assumption A14.
- **D17. Four public types without a process.** `Mask` and `MaskStream` (the mask of one stream), `LogEncoder` (bytes of the two streams in, encoded entries out) and `LogFile` (the file) are public, do no more than their names say, and need no process, no clock and, the first three, no file. Most cases of this task are tests of these four, with reads split at every position (section 8). They are public for that reason: the mask is the heart of a security rule, and it should be tested by someone who has not read it. In the first version only the wrapper process uses them. The daemon calls none of them and never writes a log file, so that a log keeps its one writer; the documentation of the crate says so (Y9), and so does the note for 200 (section 10). The later wave in which the daemon itself writes the log of a container (`docs/later.md`) can use the same four; nothing is built for it now.
- **D18. `Debug` shows no value.** The `Debug` text of `StepStart` shows the names of the environment variables and the number of values to mask, and never a value; the `Debug` text of the mask and the encoder shows no value and no output. A daemon that logs a step with `{:?}` then cannot put a secret into its own log (`CLAUDE.md`, “Errors”: a message never holds a secret value). Today the derived `Debug` of `StepStart` prints every value of the environment.
- **D19. A stream that the wrapper stops reading is cut off, not ended, and what the mask held back is then dropped.** A stream ends for real when a read finds the end of its pipe: every process that could write has gone, so bytes that the mask still holds are a part of a value that nobody completed, and they are written as they are (015 F6.8). When the wrapper itself stops reading a stream that has not ended, at the bound of D6 or after a read that failed, a process may be in the middle of writing a value, or may have written all of it while the wrapper has read only its beginning. The wrapper then writes the line it has up to the first byte that the mask holds back, and drops the held bytes and the bytes of a character that is not complete. So no leading part of a value reaches the file (`CLAUDE.md`, “Secret values never appear in YAML, state files, logs or the archive”). It costs nothing that was not lost already: the dropped bytes belong to output that is being cut off at that very place (limit LIM11). The two ends are two calls of the encoder, `end` and `cut_off` (4.4), so the pure cases can tell them apart. The main session took this decision in place of the person, who can overturn it. Assumption A15.

## 3. The path of the bytes

```
command ──stdout pipe──▶ ┌────────────────────── LogEncoder ───────────────────────┐
                         │ text (D12) ─▶ MaskStream (D9) ─▶ cut into entries (V4)  │──▶ LogFile::append
command ──stderr pipe──▶ │ text (D12) ─▶ MaskStream (D9) ─▶ cut into entries (V4)  │    attempt-<n>.log
                         └──────────────────────────────────────────────────────────┘
        one read at a time: read, clock.now(), LogEncoder::push, LogFile::append
```

The two streams share the prepared values and nothing else. What the wrapper holds in memory for one step: the prepared values (at most 64 bytes for each byte of a value, M9), one buffer for a read (at most 65 536 bytes), the encoded entries of that read (at most 30 times the read, which is the case of a read of nothing but line feeds, and one entry that earlier reads began), and per stream the beginning of a character (at most 3 bytes), the bytes that the mask holds back (at most as many as the longest value has, each with one number) and the text of one unfinished entry (at most 16 384 bytes).

## 4. Interface

Everything of 120 stays as it is, with the same signatures and the same traits: `Launcher`, `StepStart::new`, `env`, `timeout`, `grace`, `StartedStep`, `Stopper`, `StopRequest`, `request_stop`, `wrapper_is_alive`, `WrapperArgs`, `run_wrapper`, `WrapperError` with its five variants, `StartError`, `WaitError`, `StopError`, `ProcessRefError`. `StepStart` stays `Debug`, `Clone`, `Send` and `Sync`. This task adds what follows. The crate root exports every public item named here, and the comments in the code blocks are the documentation of the items.

**Who uses what.** `StepStart::log_file` and `StepStart::mask` are for the daemon. `Mask`, `MaskStream`, `LogEncoder` and `LogFile` (4.3 to 4.5) are the parts of the log writer of the wrapper process, public so that they can be tested from outside the crate (D17). In the first version the daemon calls none of the four and writes no log file. The documentation at the head of the crate says this in these words or in others (Y9).

### 4.1 What the daemon gives a step

```rust
impl StepStart {
    /// The log file of the attempt: an absolute path whose folder exists. The wrapper
    /// creates the file and writes the output of the command to it. Without this call the
    /// output of the command goes to `/dev/null`.
    pub fn log_file(self, log_file: impl Into<String>) -> StepStart;

    /// The values that must not reach the log: every place where the output of the command
    /// holds one of them is written as `MASK_TEXT`. An empty value is ignored.
    pub fn mask<I, S>(self, values: I) -> StepStart
    where
        I: IntoIterator<Item = S>,
        S: Into<String>;
}
```

For both, the last call wins: a second `mask` replaces the values of the first.

### 4.2 Constants

```rust
/// What is written in place of a masked value.
pub const MASK_TEXT: &str = "***";

/// How long the wrapper goes on reading a pipe that is still open after the shell of the
/// step was collected.
pub const LOG_DRAIN: pero_contracts::Duration = pero_contracts::Duration::from_secs(1);
```

### 4.3 The mask

```rust
/// The values to mask, prepared once for both streams of a step.
/// `Default` is the mask without values. `Debug` shows no value.
pub struct Mask { /* private */ }

impl Mask {
    /// Empty values are ignored, and a value that is given twice counts once.
    pub fn new<I, S>(values: I) -> Mask
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>;

    /// The length in bytes of the longest value, or 0 when there is none.
    pub fn longest(&self) -> usize;

    /// The mask of one stream, at the beginning of the stream.
    pub fn stream(&self) -> MaskStream;
}

/// Masks one stream of bytes that arrives in pieces. `Debug` shows no value and no byte
/// of the stream.
pub struct MaskStream { /* private */ }

impl MaskStream {
    /// Takes the next bytes of the stream and appends to `out` every byte of the masked
    /// stream that these bytes settle.
    pub fn push(&mut self, bytes: &[u8], out: &mut Vec<u8>);

    /// The stream ends here: appends what the held bytes give. Afterwards this value is at
    /// the beginning of a stream again.
    pub fn finish(&mut self, out: &mut Vec<u8>);

    /// The stream is cut off here although it has not ended: the held bytes are dropped,
    /// and nothing is appended anywhere. Afterwards this value is at the beginning of a
    /// stream again.
    pub fn cut_off(&mut self);

    /// The number of bytes that were taken and are not settled yet.
    pub fn held(&self) -> usize;
}
```

`Mask` and `MaskStream` need not be `Send` or `Sync`; a `MaskStream` may share the prepared values with the `Mask` it came from and may outlive it.

A stream has two ends (D19). `finish` is for a stream whose writer has gone: what is held is a part of a value that nobody completed, and it is let go as it is. `cut_off` is for a stream that its reader stops reading while its writer may still write: what is held may be the beginning of a value that is being written, and it is dropped.

### 4.4 The encoder

```rust
/// Turns the output of one command into the entries of its log. For each of the two
/// streams it replaces bytes that are not UTF-8, masks, cuts the text into lines and
/// entries, and encodes them as `pero_contracts::step_log::encode_line` does. It opens no
/// file and reads no clock. `Debug` shows no value and no byte of the output.
pub struct LogEncoder { /* private */ }

impl LogEncoder {
    pub fn new(mask: &Mask) -> LogEncoder;

    /// `bytes` were read from `stream` at the time `at`. Appends to `out` the entries that
    /// these bytes complete: whole lines of a log file, each with its line feed.
    pub fn push(
        &mut self,
        at: pero_contracts::Timestamp,
        stream: pero_contracts::step_log::LogStream,
        bytes: &[u8],
        out: &mut Vec<u8>,
    );

    /// `stream` ends, which was found at the time `at`: its pipe is at its end. Appends
    /// what is left of it as entries, the bytes that the mask held back among them.
    /// Afterwards that stream is at its beginning again.
    pub fn end(
        &mut self,
        at: pero_contracts::Timestamp,
        stream: pero_contracts::step_log::LogStream,
        out: &mut Vec<u8>,
    );

    /// The reading of `stream` stops at the time `at` although the stream has not ended.
    /// Appends the text of the line that has not ended, up to the first byte that the mask
    /// holds back, as one entry when it is not empty. The held bytes and the bytes of a
    /// character that is not complete are dropped. Afterwards that stream is at its
    /// beginning again.
    pub fn cut_off(
        &mut self,
        at: pero_contracts::Timestamp,
        stream: pero_contracts::step_log::LogStream,
        out: &mut Vec<u8>,
    );
}
```

The wrapper calls `end` for a stream only after a read from its pipe has returned no bytes, and `cut_off` wherever else it stops reading a stream (O6, H3).

### 4.5 The file

```rust
/// The log file of one attempt, open for appending. It has one writer: this value.
#[derive(Debug)]
pub struct LogFile { /* private */ }

impl LogFile {
    /// Creates the log file at `path` with its header and nothing else (G1).
    pub fn create(path: &std::path::Path) -> Result<LogFile, LogFileError>;

    /// Appends `entries`, which are whole encoded entries as `LogEncoder` writes them, at
    /// the end of the file.
    pub fn append(&mut self, entries: &[u8]) -> Result<(), LogFileError>;
}

#[derive(Debug, thiserror::Error)]
pub enum LogFileError {
    /// The log file could not be created. `path` is the path that was given.
    #[error("cannot create the log file {}", path.display())]
    Create {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// The bytes could not be appended. `path` is the path that was given to `create`.
    #[error("cannot write to the log file {}", path.display())]
    Append {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
}
```

The messages are part of the interface. Neither error ever holds a byte of the output.

### 4.6 The document between the two ends

Private to the crate, as in 020 and 120. It gains two members; `deny_unknown_fields` and the other members stay. A test outside the crate never writes or reads it.

| Member | Type | Written | Read |
| --- | --- | --- | --- |
| `log_file` | A string, the path | Only when `StepStart::log_file` was called | Absent means no log: the output goes to `/dev/null` |
| `mask` | A list of strings | Only when it is not empty | Absent means an empty list |

A document of the 120 form has neither member and is still a step, which is what a wrapper meets whose daemon runs an executable of that form.

### 4.7 What does not change

`run_wrapper(args, clock, input)` keeps its signature, its condition on the runtime and the table of 120, section 4.5: code 0 when the result file is written, code 1 for a `WrapperError`, signal 15 for a stop request that came before the wrapper could listen, in which case it has started no command and written nothing, the log file included (G6). No failure of the log is a `WrapperError`. The result file is `StepResult`, unchanged.

## 5. Behaviour

“The shell”, “held”, “collected” and “the clock” are as in 120, section 5. “A step with a log file” is a step whose `StepStart` was given `log_file`. “The header” is the 11 bytes `pero-log 1` and a line feed, which `LogHeader::default().encode` writes. “The text of a stream” is its bytes after V1. T0 in the examples is `2026-12-25T03:00:00.000Z`.

The letters of the statements: B the builder and the document, O the capture, V the encoder, M the mask, G the file, H the end of the capture, J failures of the log, I what stays invisible, Y the discipline of the code.

### 5.1 The builder and the document

- B1. `StepStart::log_file(path)` and `StepStart::mask(values)` return the step with that log file and those values; the last call of each wins. Neither changes anything else of the step, and both may be combined with `env`, `timeout` and `grace` in any order.
- B2. A `StepStart` that was given neither is the step of 120: the document that `Launcher::start` writes for it has no member `log_file` and no member `mask`, and the wrapper treats its command as 120 C2 says.
- B3. `mask` without `log_file` has no effect: there is no log to mask.
- B4. The wrapper reads a document with `log_file` and without `mask` as a step with a log and no value, and it accepts a document without either member.

### 5.2 The capture

These hold for a step with a log file. For a step without one, 120 C2 holds unchanged.

- O1. The standard output and the standard error of the shell are two pipes, one each, whose reading ends the wrapper holds. Once the shell is started the wrapper holds no writing end of either pipe, so a pipe ends when every process of the command that holds it has ended or closed it. The standard input of the shell is `/dev/null` (120 C2). The working directory, the environment, the process group and the arguments of the shell are as in 120 C1, P2.
- O2. Nothing that the command writes to its standard output or standard error appears in the standard output or the standard error of the wrapper or of the daemon (120 C2). The command gets no other file of the wrapper. The shell is started with three descriptors that come from the wrapper: 0 is `/dev/null`, 1 is the writing end of the pipe of standard output, 2 is the writing end of the pipe of standard error. Every other descriptor that the wrapper process opened or was given by the launcher is closed in the shell: the reading ends of the two pipes, the log file, the standard input of the wrapper, on which the document arrived, the standard output and the standard error of the wrapper, and the descriptors of its runtime. A descriptor that the wrapper process itself inherited open, from a daemon that was started with one, is not the wrapper’s to close and passes through.
- O3. From the start of the shell to the end of the capture (H1) the wrapper reads both pipes, in every state of 120, section 5.5: while the command runs, during the wait of a stop, after a kill. One read takes at most 65 536 bytes. The wrapper never reads one pipe to its end before it looks at the other: a command may write to one stream only, or to both in any pattern and amount.
- O4. For every read that returns bytes the wrapper does, in this order: read `at = clock.now()`; call `LogEncoder::push(at, stream, bytes, …)`; append what that call produced to the log file with one call of `LogFile::append`, when it produced anything. It does this before it handles the next read of either pipe, and it keeps no entry back for a later write. The one exception is a read that returns at or after the bound of H3, whose bytes are not written.
- O5. So the entries of one stream are in the file in the order in which the command wrote them, and an entry of one stream stands before an entry of the other when the wrapper completed it first. Nothing more is promised about the order between the two streams.
- O6. A stream ends when a read from its pipe returns no bytes. The wrapper then reads `at = clock.now()`, calls `LogEncoder::end(at, stream, …)`, appends what that produced, and closes its end of that pipe. A read that returns an error does not end the stream; the wrapper stops reading it: it logs the error once at the level `warn`, with the step key and without any byte of the output, reads `at = clock.now()`, calls `LogEncoder::cut_off(at, stream, …)`, appends what that produced, and closes its end of that pipe (D19).
- O7. The capture does not keep the stop sequence waiting. The statements of 120, sections 5.3 to 5.6, hold for a step with a log file whatever the command writes and however fast: a stop request and a passed deadline are found, and the signals of 120 S10 are sent, as for a command that writes nothing. This holds against a pipe that is always readable too: between two reads of one pipe the wrapper gives the stop sequence its turn. It looks at what the sequence waits for at that moment, which is the notification of an ended child, a stop request, and the clock against the deadline or the end of the grace, and it acts on what it finds before it reads that pipe again. So a signal is late by the handling of one read of each pipe at most, the write of its entries included (limit LIM8).
- O8. A command that writes faster than the wrapper can write the file is slowed down by its full pipe, as with any reader of a pipe. The wrapper never holds more of the output in memory than section 3 says.

### 5.3 The encoder

`LogEncoder` works on each stream by itself. For one stream, “the bytes” are all the bytes given to `push` for that stream since its beginning, in the order of the calls.

- V1. **Text.** The bytes become text exactly as `String::from_utf8_lossy` would turn the whole of them into text, with U+FFFD in the same places and in the same number, also where bytes that are not valid lie across two calls of `push`. A character whose bytes arrive in two, three or four calls is one character. The encoder holds at most the first 3 bytes of a character that is not complete.
- V2. **Mask.** The text is masked as one stream, as section 5.4 says for a `MaskStream` of the mask that `LogEncoder::new` was given. “The masked text” is what that mask has let go so far.
- V3. **Lines.** The masked text is cut at every line feed. The line feed belongs to no text. A carriage return, a NUL byte and every other character stay in the text as they are; nothing is trimmed.
- V4. **Entries.** A line of at most `MAX_TEXT_LEN` bytes (16 384) is one entry, with `continued` false; an empty line is an entry with an empty text. A longer line is several entries: each takes as many whole characters as fit into `MAX_TEXT_LEN` bytes, so a text may be up to 3 bytes shorter than the limit, and every entry after the first has `continued` true. A line of exactly `MAX_TEXT_LEN` bytes is one entry and is not followed by an empty one.
- V5. **When an entry is written.** `push` appends an entry to `out` when the masked text holds the end of that entry: the line feed of its line, or, for a line that is longer than an entry holds, the first character that no longer fits. Until then the text of the entry stays in the encoder, at most `MAX_TEXT_LEN` bytes of it. An entry is never written in parts.
- V6. **Encoding.** An entry is appended as `pero_contracts::step_log::encode_line(out, at, stream, continued, text)` appends it (015 W1), where `at` is the argument of the call of `push`, `end` or `cut_off` that appends it. All entries that one call appends carry the same time. What `out` held before stays in front, unchanged.
- V7. **The end of a stream.** `end(at, stream, out)` does, in this order: a character that is not complete becomes one U+FFFD; the mask of the stream finishes (M6) and lets go what it held back; the masked text is cut as V3 and V4 say; and the text that is then left without a line feed, when it is not empty, is appended as one more entry. Afterwards the stream is at its beginning: bytes of a later `push` belong to a new stream, and its first entry has `continued` false.
- V8. **Splits do not matter.** For a given mask, the list of the entries of one stream, each with its `continued` and its text, depends only on the bytes of the stream up to its `end`, and not on how they were divided among the calls of `push`. It is the list that V1 to V4 give for the whole of them, with what V7 adds. Only the times depend on the calls. The same holds for a stream that is cut off, with the list of V12.
- V9. **The streams are apart.** Bytes of one stream never complete a character, a value or a line of the other, and `end` or `cut_off` of one changes nothing of the other. Calls for the two streams may alternate in any way.
- V10. `push` with no bytes appends nothing. `end` and `cut_off` for a stream at its beginning append nothing.
- V11. `push`, `end` and `cut_off` never fail and never panic, whatever the bytes. Every text they encode has at most `MAX_TEXT_LEN` bytes, is valid UTF-8 and holds no line feed, so every line they append is one that `LogEntry::decode` of 015 reads back as a `LogEntry::Line` with the same parts.
- V12. **A stream that is cut off.** `cut_off(at, stream, out)` does, in this order: it drops the bytes of a character that is not complete; it cuts the mask of the stream off (M6), which drops the bytes that the mask held back and adds no text; and the masked text that is then left without a line feed, when it is not empty, is appended as one entry, with the time `at` and with `continued` as V4 gives it for that part of its line. Nothing else is appended: there is no U+FFFD for the dropped character and no replacement for the dropped bytes. Afterwards the stream is at its beginning, as after `end`. So what the calls for one stream have appended up to and with a `cut_off` is the list of entries that V1 to V4 give for this text: the bytes of the stream without the bytes of a last character that is not complete, turned into text by V1, and of that text the part in front of its longest end that is a beginning of a value, masked as M6 says. That list does not depend on how the bytes were divided among the calls of `push` (V8).

### 5.4 The mask

“The stream” of a `MaskStream` is all the bytes given to `push` since its beginning, in order. A `MaskStream` works on bytes; a value is the bytes of its string.

- M1. `Mask::new` ignores every empty value, and a value that is given more than once counts once. The order of the values plays no part. `Mask::default()` and `Mask::new` of nothing but empty values are the mask without values, for which `longest()` is 0. Otherwise `longest()` is the length in bytes of the longest value.
- M2. **The definition.** An occurrence is a pair of a position in the stream and a value such that the bytes of the stream from that position on begin with the bytes of the value. A byte of the stream is covered when it lies inside at least one occurrence. The masked stream is the stream in which every longest run of covered bytes is replaced by the three bytes of `MASK_TEXT`, and every other byte stays as it is, in its place.
- M3. So, with the values in quotes:

  | Values | Stream | Masked stream | Why |
  | --- | --- | --- | --- |
  | `abc`, `bcd` | `xabcdy` | `x***y` | Two occurrences that overlap are one run |
  | `abc`, `b` | `abc b ab` | `*** *** a***` | A value inside another, and on its own |
  | `aa` | `aaaaa` | `***` | Occurrences of one value that overlap |
  | `ab` | `abab ab` | `*** ***` | Occurrences that touch are one run |
  | `b`, `abc` | `abd abc` | `a***d ***` | The beginning of a longer value that does not come |
  | `x` | `xxx-x` | `***-***` | A value of one byte |
  | `a`, a line feed, `b` | `xa`, a line feed, `by` | `x***y` | A value with a line feed |
  | `a*` | `aXa*` | `aX***` | A value that holds the byte of the replacement |
  | the empty value | `abc` | `abc` | Ignored |

- M4. **Splits do not matter.** The bytes that the calls of `push` and the one call of `finish` append to `out`, taken together, are the masked stream of M2, for every way of dividing the stream among the calls of `push`, one byte per call included. `push` with no bytes appends nothing.
- M5. **What is held back.** After every call of `push`, `held()` is the length of the longest end of the stream that is a beginning of a value, where a whole value counts as a beginning of itself; it is 0 when no end of the stream begins a value, and always for a mask without values. So `held()` is never more than `Mask::longest()`. Everything in front of the held bytes is settled: `push` has appended it, as it is or as part of a replacement. A replacement is appended when the first byte of its run is settled.
- M6. **The two ends.** `finish` appends what the held bytes give under M2 for a stream that ends there: held bytes that are covered are replaced, and the others are appended as they are, also when they are the beginning of a value. `cut_off` appends nothing and drops the held bytes. So when a stream is cut off, what the calls of `push` have appended is this, of the bytes pushed so far: every byte in front of the held ones that is not covered, as it is and in its place, and `***` for every longest run of covered bytes that has a byte in front of the held ones. It follows that no byte of an occurrence has been appended as it is, whatever bytes the writer of the stream goes on to write: an occurrence that the pushed bytes hold whole is covered, and one that they only begin lies in the held bytes (M5). After `finish` and after `cut_off`, `held()` is 0 and the next `push` begins a new stream: an occurrence never spans either of them.
- M7. No byte of the stream reaches `out` before `push` or `finish` has settled it, and `out` only grows: what a call appended is never taken back. `cut_off` settles nothing.
- M8. When the stream is valid UTF-8, every value being a string, the masked stream is valid UTF-8 too, and so is everything appended up to the end of any call of `push` that ended on a character boundary of the stream.
- M9. **Cost.** Preparing the values takes time in proportion to their total length. A prepared `Mask` holds at most 64 bytes for each byte of a value, and a constant of at most 4 096 bytes: it keeps its states in flat tables that are cut to their length, with no list, map or table of its own per state, and with no table that has an entry for every byte value in every state. While it is being prepared it may hold a few times that for a moment. A `MaskStream` holds at most `Mask::longest()` bytes of the stream, with a number for each. The work per byte of the stream is bounded by a constant on average over the stream, whatever the number of values and whatever their lengths: in particular a stream of one repeated byte under a value of 4 096 such bytes costs no more per byte than any other stream. Why 64 is enough: a state needs four numbers, which are where its edges begin, where to go on when no edge fits, its depth, and the length of the longest value that ends in it, and there is one edge of a byte and a number for each state but the first. That is 48 bytes for each byte of a value with numbers of 64 bits and 24 with numbers of 32 bits, counted and not measured (U5). So ten values of 40 bytes take at most 30 KB, a key of 4 096 bytes at most 260 KiB, and the longest value that the provider of 132 gives, 32 768 bytes, about 2 MiB, in the one wrapper whose step has that value. The wrapper is not in the budget of the idle daemon, but one runs for every running step.
- M10. `push`, `finish`, `cut_off` and `held` never fail and never panic, whatever the bytes and the values.

### 5.5 The log file

- G1. `LogFile::create(path)` does, in this order: it creates the file `.` + the file name of `path` + `.tmp` in the folder of `path` as a new file, after it has removed what had that name and was no folder (124, NF1 to NF5); it writes the header to it; it gives that file the name `path` by one rename. The value it returns appends to that very file. No folder is created. (Text of 124: the first step, which no longer empties a file that exists.)
- G2. So from the moment a file has the name `path` it begins with the complete header. A file that had the name `path` before is replaced by the rename and is never changed: a handle that was opened on it earlier still reads its old bytes.
- G3. When any step of G1 fails, `create` returns `LogFileError::Create { path, source }` with the path that was given and the error of the system. Whatever had the name `path` before is then untouched, and the temporary file is removed when it had been created; if that removal fails too, it stays behind and the error is still the first one. A `path` without a file name, such as `/` or the empty path, gives `Create` with a source of the kind `std::io::ErrorKind::InvalidInput`, and nothing is created.
- G4. `LogFile::append(entries)` writes all the bytes of `entries` at the end of the file, directly behind what `create` and the earlier calls wrote, and returns when the system has taken them all. A write that the system took only in part is continued with the rest. `append` of no bytes writes nothing. A failure gives `LogFileError::Append { path, source }`; the file then holds some beginning of `entries`, perhaps none of it.
- G5. Nothing else ever happens to a log file through `LogFile`: no byte that is in it is changed or removed, it is never made shorter, and nothing is written anywhere but at its end (015 F7.2). **Interim (123):** there is no second rename, because nothing is dropped; the header never has `gap=` and the file holds no note.
- G6. **In the wrapper.** For a step with a log file the order of 120 R2 becomes: read the input to its end and read the document; install the two listeners; create the log file, with `LogFile::create` of the path of the document; read `started_at`; start the shell. A wrapper process that SIGTERM ended before it could listen has therefore created no log file (120 R3).
- G7. The log file is created whenever the installation of the listeners has been tried, also when it failed (120 R4), and before any step result is written. So when a step with a log file has a result file, its log file exists too, with one exception: its creation failed (J1, J2).
- G8. A command that writes nothing, and a command that was not started, leave a log file of exactly the header.
- G9. **What the file holds at any moment.** The header, then whole entries, then at most the beginning of one entry, which is a write that the system has not completed (015 F6.5, F7.3). This also holds when the wrapper process is killed at any moment. Before the rename of G1 there is no log file, and a wrapper that died then leaves at most the temporary file behind.
- G10. **Nothing is flushed.** Neither `create` nor `append` asks the system to write its buffers out, for the file or for the folder.

### 5.6 The end of the capture

- H1. The capture ends when the wrapper has stopped reading both streams: each has ended or was cut off after a read that failed (O6), or the bound of H3 was reached, whichever comes first. After its end the wrapper reads nothing more from the command, has closed both pipes, and appends nothing more to the log file, which it closes.
- H2. `ended_at` is as 120 T5 says: the time of the clock read after the shell has been collected. It does not wait for the capture.
- H3. **The bound.** When the shell has been collected and a stream has not ended, the wrapper goes on as O3 to O6 say until the clock reaches `ended_at.saturating_add(LOG_DRAIN)`; that moment is “the bound”. Bytes that a read returns before the bound are written as O4 says. The wrapper finds the bound in two ways, and the first one found ends the capture:
  - *While it has nothing to read*, it waits for the bound with `clock.sleep_until`.
  - *After every read that returned bytes*, it compares the time that O4 has just read with the bound. When that time is the bound or later, the bytes of this read are not written, and no read follows. A read that returned no bytes is the real end of its stream at any time (O6). So the bound holds against a pipe that is always readable too: the look at the clock is a part of every pass, and a process that writes without a pause cannot hold the capture for longer than one read past the bound.

  At the bound the wrapper cuts off every stream that has not ended: it reads the clock, calls `LogEncoder::cut_off`, appends what that produced, and closes the pipe. So a line without its end is written then, up to the first byte that the mask holds back. The held bytes, the bytes of a character that is not complete and what the wrapper has not read are not written (D19; limits LIM3, LIM11).
- H4. The wrapper sends no signal because of a pipe, on no path. A process that still holds a pipe when the capture ends is left alone (120 D5, S12); nothing may be signalled once the shell is collected (120 D2). Such a process finds the pipe closed at its next write (limit LIM6).
- H5. **The order at the end.** The wrapper writes the step result (120 E5) after the capture has ended and the log file is closed. So once the result file of an attempt exists, the log file of that attempt is complete and never changes again. It then ends with a line feed or is the header alone, unless a write to it failed (J3).
- H6. A stop request that arrives after the shell was collected changes nothing: no signal, no shorter and no longer bound. The step timeout plays no part after the collection.
- H7. The wait of 120 T6 gains this one moment and no other: the wrapper waits with `clock.sleep_until` for the deadline of the step, for the end of the grace and for the bound of H3, and uses no other timer. The comparison of H3 after a read uses the time that O4 reads anyway and is no wait.
- H8. On the path of 120 E6, where the system cannot wait for the shell and no result is written, the wrapper stops reading and closes the log as it is; nothing more is promised for that log than G9.

What this means for the two paths of 120, section 10.1:

| Path | A pipe is still held by | What the wrapper does |
| --- | --- | --- |
| The command ended by itself | A process that the command left behind (120 D5) | Reads for at most `LOG_DRAIN` on the clock after `ended_at`, then writes the result. The process is not signalled |
| The command was stopped | A process that left the group, one of another user, or one that a kill missed (120 K-L2, K-L3, K-L10) | The same |
| Either | Nobody: every process that held the pipes has ended | The pipes end, and the capture ends with them, without the clock |

### 5.7 Failures of the log

- J1. When `LogFile::create` fails, the wrapper starts no command and writes the result as 120 E3 does for a shell that cannot be started: `exit` is `NotStarted { error }`, `ended_at` equals `started_at`, both are the time of the clock when the failure is found, and `stop` is absent. `error` is `cannot create the log file `, the path as the document has it, `: ` and the `Display` text of the error of the system, all in one line. `run_wrapper` returns `Ok(())` when that result is written.
- J2. When the installation of a listener failed (120 R4), the result is the one of R4, with its text, whether or not the log could be created.
- J3. When `LogFile::append` fails, the wrapper logs one line at the level `warn` with the path of the log, the step key and the error of the system, and from then on appends nothing to the log of this attempt: not the rest of that write, not later entries, not on a later attempt to write. The file stays as the failed write left it (G9).
- J4. After J3 the wrapper goes on reading both pipes exactly as before, up to the end of the capture (H1, H3), and drops the bytes. The command is not signalled, is not slowed down more than by an ordinary reader, and its `exit`, `stop`, `started_at` and `ended_at` are what they would have been without the failure. The result file is written as without it and differs by one member, `log_stop` (J5). (Text of 123: the last sentence, and the result file taken out of the one before it.)
- J5. No failure of the log makes `run_wrapper` return an error. A failure of the log is written into the step result in two ways and in no other: a log that could not be created, by J1; and a log that the wrapper gave up (J3), by the member `log_stop` with the value `write_failed` (019, M1 to M5; 123, section 5.6). (Text of 123: the second sentence. The statement ended “and none is written into the step result other than by J1.”)

### 5.8 What stays invisible

A “value” here is a value to mask or a value of the environment of the step.

- I1. A value to mask reaches the wrapper process only inside the document on its standard input. It is in no argument of any process, not in the environment of the wrapper process, and in no file that the daemon’s end or the wrapper writes.
- I2. The text that `Debug` gives for a `StepStart` holds no value of the environment and no value to mask. It may hold the names of the variables and the number of values.
- I3. The text that `Debug` gives for a `Mask`, a `MaskStream` and a `LogEncoder` holds no value to mask and no byte that was given to `push`.
- I4. No error of the crate and no log line of the wrapper or of the launcher holds a value or a byte of the output of the command (120 S13). A log line about the log names the path, the step key and the error of the system.
- I5. For a step with a log file, an occurrence of a value to mask in the text of one stream never reaches the log file, in no entry and in no part of an entry, at no moment: not while the bytes are held back, not across two reads, not across the cut between two entries, not across a line feed (015 F6.8). Where the wrapper cuts a stream off (O6, H3), no byte of an occurrence that the text read so far only begins reaches the file either (M6). The one beginning of a value that a log can show is at the real end of a stream (limit LIM3). The log file is the only place where the wrapper writes output of the command.

### 5.9 The discipline of the code

Checked by review (test cases of kind C).

- Y1. Outside its tests the crate starts no thread and no task: it contains no `std::thread`, no `spawn_blocking`, no `spawn_local` and no `tokio::spawn`. The capture is polled inside the future of `run_wrapper`, together with the stop sequence (D5).
- Y2. The capture reads the time only with `clock.now()`, once per read and once for every stream that it ends or cuts off, and waits only with `clock.sleep_until` (H7). It has no path on which a read that is ready keeps it from the looks of O7 or from the comparison of H3: no inner loop that reads one pipe until it has nothing more, and no choice among ready events that takes a ready read first every time while the listeners and the clock wait.
- Y3. The rules K1 to K7 of 120 hold unchanged. The code of the capture, of the mask, of the encoder and of the log file names no `pero_platform::send_signal`, no `SignalTarget` and no `Signal`, and receives no sender.
- Y4. The capture is written against values it is given: two sources of bytes, which are anything that implements `tokio::io::AsyncRead`; a sink for encoded entries, of which `LogFile` is one; the clock; and the moment at which the shell was collected. Unit tests drive it with pipes in memory (`tokio::io::duplex`), a `ManualClock` and a sink that fails, and start no process.
- Y5. `Mask`, `MaskStream` and `LogEncoder` use nothing of Tokio, no file and no clock, and `LogFile` uses only `std::fs` and `std::io`.
- Y6. The crate holds no `unsafe`, no `cfg(target_os)` and neither of the texts `unsafe_code` and `target_os` under `src` (frozen case 81 of 010), and nothing of the system beyond `std` and Tokio. It adds no dependency (section 9).
- Y7. The pipes and the log file are opened only through `std` and Tokio, which open them so that a started program does not inherit them (O2). No code changes that.
- Y8. The private document type and `StepStart` have no derived `Debug` that prints values (I2).
- Y9. The documentation at the head of the crate (`lib.rs`) says who uses the four public types of 4.3 to 4.5: in the first version the wrapper process alone; the daemon calls none of them and writes no log file, because a log has one writer (D17).

### 5.10 The statements of 120 that this task touches

Everything of 120, section 5, holds for every step unless this list says otherwise. No frozen test of 120 has to change (section 8.5).

| Statement of 120 | With this task |
| --- | --- |
| C2, on the two outputs | Holds as it is for a step without a log file. For a step with one, O1 replaces `/dev/null`; the sentences on standard input and on the outputs of the wrapper and the daemon hold for both |
| R2, the order | G6 adds the creation of the log between the listeners and `started_at` |
| R4 | Holds; before the result of R4 is written, the log is created when the document names one (G7, J2) |
| T6 | H7 adds one wait |
| E3 | J1 adds one more reason for `NotStarted` |
| E5 | The result is written after the capture has ended (H5) |
| S13 | I4 adds the output of the command and the values to mask |
| 4.5, the table of exits | Unchanged (4.7) |
| Unit case 65, the test of C2 | Stays for a step without a log file; a test of O1 is added for a step with one (test case 96) |

## 6. Examples

The step has a log file. The clock stands at T0 unless a line says otherwise.

**The command `echo hello; echo oops >&2`.** The file, byte for byte, when the wrapper read standard output first:

```text
pero-log 1
2026-12-25T03:00:00.000Z out hello
2026-12-25T03:00:00.000Z err oops
```

The two entries may stand in the other order (O5).

**The command `exit 0`**, and a command that could not be started: the file is the header alone, 11 bytes.

**A value.** The step was given `mask(["tok-121-not-real"])` and the command is `echo "token=$TOKEN"` with that value in the variable `TOKEN`:

```text
pero-log 1
2026-12-25T03:00:00.000Z out token=***
```

**A long line.** The command `printf '%020000d\n' 0` writes 20 000 zeros and a line feed. The file holds two entries: `… out ` and 16 384 zeros, then `… out+` and 3 616 zeros.

**Bytes that are not text.** `printf 'a\377b\n'` gives the entry `… out a�b`, where the middle character is U+FFFD, three bytes in the file.

**A line without its end.** `printf 'no newline'` gives the entry `… out no newline`, written when the stream ends.

**Two reads with the clock moved in between.** The command writes `one` and a line feed to standard output, waits for the test, then writes `two` and a line feed to standard error. The test sees the first entry in the file, moves the clock by 5 seconds and lets the command go on:

```text
pero-log 1
2026-12-25T03:00:00.000Z out one
2026-12-25T03:00:05.000Z err two
```

**The encoder alone.** With `mask` of the one value `s3cr3t-not-real`, `enc = LogEncoder::new(&mask)` and an empty `out`:

| Call | Appended to `out` |
| --- | --- |
| `enc.push(T0, Out, b"key=s3cr3t-", out)` | Nothing: the line has not ended |
| `enc.push(T0 + 2 s, Out, b"not-real\nnext", out)` | `2026-12-25T03:00:02.000Z out key=***` and a line feed |
| `enc.end(T0 + 3 s, Out, out)` | `2026-12-25T03:00:03.000Z out next` and a line feed |

**A stream that is cut off.** With `mask` of the one value `tok-121-not-real`, a new `enc` and an empty `out`:

| Call | Appended to `out` |
| --- | --- |
| `enc.push(T0, Out, b"last tok-121-not-re", out)` | Nothing: the line has not ended, and `tok-121-not-re` may begin the value |
| `enc.cut_off(T0 + 1 s, Out, out)` | `2026-12-25T03:00:01.000Z out last ` and a line feed: the text is `last` and one space, and the held bytes are dropped |

With `enc.end(T0 + 1 s, Out, out)` in the place of the second call, the entry has the text `last tok-121-not-re`: the stream ended there, and nobody wrote the value.

**The log cannot be created**, because its folder does not exist: no command is started, and the result holds `"exit":{"kind":"not_started","error":"cannot create the log file /data/x/attempt-1.log: No such file or directory (os error 2)"}` with `ended_at` equal to `started_at`. The text after the path is the one of the system.

## 7. Process safety

Section 6 of the 120 specification, X1 to X11, binds every session of this task: the acceptance test author, the developer, the code reviewer and the integration tester. It binds as it stands, with one change that XL2 states: X7 is widened by one command. A breach is a P0 finding. In addition:

- XL1. **The capture signals nothing.** No code of this task sends a signal, and none builds a process id (Y3). A test of this task that is not a test of the stop sequence needs no recorder for that reason alone; a test that drives the stop sequence keeps X4, X6 and X11 of 120.
- XL2. **Tests without a process, and the one widening of 120 X7.** The tests of `Mask`, `MaskStream`, `LogEncoder` and `LogFile` start no process and hold no sender. The acceptance tests among them live in a target of their own, `wrapper_logs_pure`, which never names `Launcher`, `launcher`, `Sandbox::start_daemon` or `pero_exe`. On a tree with a mutant, a changed condition or unfinished code (120 X7), exactly these two commands may be run:

  ```
  cargo test -p pero-wrapper --lib -- --skip real::
  cargo test -p pero-acceptance --test wrapper_logs_pure
  ```

  The second command is the widening. 120 X7 allows the first alone and names “the acceptance tests” among what is not run on such a tree, because each of them builds the `pero` binary from the tree and starts it. The target `wrapper_logs_pure` does neither: the harness builds and starts the binary only through `pero_exe`, which this target never names, so nothing of the tree runs in it but the four types, and none of them can reach a sender (Y3). The reason of X7 therefore does not apply to it, and nothing else of X7 changes. Everything else waits until the first of the two is green, as 120 X7 says: `real::`, the target `wrapper_logs`, `cargo test --workspace` and `scripts/check.sh`. The developer of this task changes the code around the stop sequence (`command.rs`, `shell.rs`), so this order applies to the whole of the development.
- XL3. **Everything a test starts ends by itself within 30 seconds, whatever the wrapper does** (120 X5), and that includes every process that a test command leaves behind. Two things could keep a command of this task from its end, and neither can:
  - *Time.* The longest commands are those that sleep for 25 seconds, the commands with gates (cases 54, 58 and 62), which give up after 200 rounds of a tenth of a second in all (23 seconds as measured in 120), and the process of 20 seconds that case 68 leaves behind. A command whose gate gives up writes nothing more that could block: case 58 leaves at once.
  - *A write into a pipe that nobody reads.* With `/dev/null`, as in 120, a write could not block. With a pipe it blocks when the pipe is full and the wrapper does not read, and no test may signal the writer (120 X2). So no command of a test writes more to one stream than an empty pipe takes without a reader, unless the test has seen everything written before in the log, which proves that the wrapper has read it and that the pipe is empty again. An empty pipe takes 65 536 bytes on both systems: on macOS that is measured (`notes.md`), for Linux it is the capacity that `pipe(7)` documents, not measured here. The largest amounts are the 20 001 bytes of LONG in one piece and the at most 11 490 bytes of one round of BIG, whose next round waits for the test; every other command writes less than 2 000 bytes to a stream in all, and the process that HOLDER leaves behind writes 5 bytes. So with a wrapper that reads nothing at all, which is a likely state during development, every command still ends by itself. The one state in which this does not hold is a machine that gives smaller pipes (limit LIM16).

  No test and no test command signals a process that was left behind; it ends by itself.
- XL4. **The unit tests of `real`** run only commands that end at once and leave nothing behind (120 X6). With a `ManualClock` that never moves, the bound of H3 never passes, so a command of `real` that left a process on a pipe would make its test wait until that process ends. The bound is tested with pipes in memory and scripted sources (Y4) and in the acceptance tests, which move the clock and have a watchdog. The unit tests outside `real` have no watchdog, so each of them is written to fail and not to hang when the capture is wrong (`test-cases.md`, “Unit tests”).
- XL5. **No test asserts what 122 changes** (120, design review 2, F16). No acceptance case of this task stops a step in which a process outlives the shell, and none asserts the moment of a kill or `ended_at` of such a step. The cases that stop a step with a log use commands whose group is empty when the shell has ended, or whose shell runs until the kill (`test-cases.md`, “What 122 changes”).
- XL6. **No test asserts the interim of this task.** No acceptance case writes more than 1 MiB into one log, so every case holds unchanged when 123 adds a cap of 50 MiB by default. No case asserts that a log has no note because it is large.
- XL7. **Leftovers** (120 X9). After the tests and after the 30 seconds of XL3, the session looks with `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl pero_wrapper-` and `pgrep -fl wrapper_logs-`; the last two find a hung unit test binary and a hung acceptance test binary (120, design review 2, F19). For every wrapper that the first look finds it also runs `pgrep -P <id of that wrapper>`, which lists the shell of its step: a wrapper that hangs can hold a shell that is blocked in a write (LIM16) or that has not been collected. A process that is left is written to `notes.md` with its id, the shell of a wrapper with the id of that wrapper, and is not signalled.
- XL8. **Output of test runs goes to files**, not through a pipe to another program, so that a wrapper that is left cannot hold the pipe of the session open (120, design review 2, F20).
- XL9. **No real secret.** Every value to mask in a test, in an example and in a command is plainly made up and holds the text `not-real`, or is a short text of letters such as `abc`.
- XL10. **Prototypes of this task are pure.** A prototype of the mask, the encoder or the file is a function over bytes and files under `target/`; it starts no `pero wrapper` and sends no signal. Whoever must look at the behaviour of a pipe uses a child that ends by itself at once, or no child at all: how much a pipe takes can be seen in one process, with writes that do not block.
- XL11. **The one child that a test starts itself.** Acceptance case 134 runs `/bin/sh -c` with its own test command as a child of the test, to see which descriptors the test process hands to every child: once, and a second time only when its first comparison fails (U8). That command ends at once, writes one file into a folder of the test, starts nothing and signals nothing, and the test collects it with `std::process::Command::status`. No other test of this task starts a process outside `pero_acceptance::launcher`.

## 8. How it is tested

### 8.1 Without a process

Most cases are tests of the four public types and need no process: the mask against the definition of M2, the encoder against V1 to V7, with the stream divided at every position, and the file against G1 to G5 in a temporary folder. As acceptance tests they are the target `tests/acceptance/tests/wrapper_logs_pure/`. Such a test computes what it expects with code of its own, written from M2 and from V1 to V4 in the plainest way: a list of covered bytes, `String::from_utf8_lossy`, a split at line feeds. For a stream that is cut off it leaves out the longest end that is a beginning of a value, as M6 and V12 say. It reads the lines that the encoder appends with `LogEntry::decode` of 015. Where a case says “generated”, the inputs come from a small generator inside the test, with the seed that the case names and with draws in a fixed order, so every run tests the same inputs; the test reads neither the time nor the randomness of the system, and no package is added for it. A generated case says how its streams are divided, and it puts the cuts where they matter: in pieces of a few bytes, so that they fall inside characters and inside values, and around the border of an entry.

### 8.2 Time

No test waits for time to pass.

- **Entries.** The encoder takes the time as an argument. In a test with a real wrapper the clock file of the sandbox stands still between the moves of the test, so every time in a log is one the test set: the test waits until it sees an entry in the file, moves the clock, and lets the command go on by writing a file (case 54).
- **The bound of H3.** In the crate, with pipes in memory and a `ManualClock`: the test waits for the pending sleep, checks that its deadline is `ended_at + LOG_DRAIN` and moves the clock. With a real wrapper (case 68) the test cannot see the moment at which the shell is collected. So it waits until the lines that the command wrote before its end are in the file, and then moves the clock by one second at every look that does not find the result file. Whichever of the two came first, the collection or the first move, the bound passes at the latest one move after the collection. The case therefore asserts no exact `ended_at`.
- **The bound against a pipe that is always readable.** In the crate, with a scripted source that is readable at every read and moves the `ManualClock` itself at one of its reads (unit case 135): the capture has to end at that read, and a capture that looks at the clock only when it has nothing to read runs into the limit of the source, which fails the test. No such case runs with a real process: a command that writes without a pause would not end by itself.
- **A pipe that ends.** Needs no clock: the wrapper is woken by the end of the pipe (cases 65 and 67).
- **In-process tests cannot hang.** They have no watchdog, because code of the crate may not read real time. So no unit test of the capture awaits something that only a correct capture brings about: its sources and its waits are bounded, and at the bound the test panics with what it waited for (`test-cases.md`, “Unit tests”).

### 8.3 Real processes

The acceptance tests with a real wrapper are the target `tests/acceptance/tests/wrapper_logs/`. They start the wrapper only through `pero_acceptance::launcher` and wait only with `wait_for` and `wait_wrapper`, as the tests of 120 do (120 X10). Each step gets a log file and a result file in a folder that the test creates. Their commands are in `test-cases.md`, each with the time after which it ends by itself and with what it writes to a pipe at most (XL3).

The command of case 58 writes more than a pipe holds, in rounds, and waits after every round for a file that the test writes when it has seen the round in the log. The test needs nothing new of the harness for that: “wait until the log has n lines” is `wait_for` with a look that reads the log file, and the file is written with `std::fs::write`. Both are functions of the `support.rs` of the new target, as the gates of 120 are functions of the `support.rs` of `wrapper_run`. The frozen harness file of 120, `tests/acceptance/src/wrapper.rs`, gives `launcher` and `wait_wrapper`, and that is all these tests take from it.

How a test reads a log: it reads the whole file; the first 11 bytes must be the header, and `LogHeader::decode` of the first bytes must give a header without a note and the length 11; the rest is cut at line feeds, and every piece that ends with a line feed must be a `LogEntry::Line` under `LogEntry::decode`. Bytes after the last line feed are an entry that is being written and are left out (015 F4); after the wrapper has ended there must be none (H5).

The unit tests with real processes (module `real`) cover a command that writes to both streams and ends at once, and the file of a command that could not be started (XL4).

### 8.4 Both systems

As in 120, section 7.4: `scripts/check.sh` runs on macOS locally and on Linux in the pull request check. The test commands use what `sh` of both systems has: `echo`, `printf` with `%d` and an octal escape, `trap`, `wait`, `exec`, also with a redirection alone (`exec 7</dev/null`), `( … ) &`, `$(( ))`, `[`, `if`, `while`, `for`, a redirection to a descriptor that a variable names (`>&$fd`), and the programs `sleep` and `cat` from `/usr/bin:/bin`. `printf '%020000d\n' 0` and `printf 'a\377b\n'` were run under `/bin/sh` and `/bin/dash` of macOS with the same bytes, and so were the commands BIG, with every file of its gates already there, and FDS (`notes.md`, section 14).

### 8.5 The frozen tests of 120

`tests/acceptance/tests/wrapper_run/**` and `tests/acceptance/src/wrapper.rs` are frozen (at commit 0f7ab0f). **This task changes no line of them, and no other line of the harness, and they keep passing as they are.** The reason is D1: every step of those tests, and every step that the engine stub starts for the daemon tests of 020 and 120, is built with `StepStart::new` and names no log file, so the wrapper runs it on the path of 120, with `/dev/null` for both outputs, no pipe, no capture, no log file and no bound of H3. Three points in detail:

- The signatures that the frozen files use are unchanged (4): `StepStart::new` with six arguments, `env`, `timeout`, `grace`, `Launcher::new`, `Launcher::start`, `StartedStep`, `Stopper`, `request_stop`, `wrapper_is_alive`.
- Case 16 of 120 (a process left behind, `ended_at == T0`, no clock move) and case 4 (nothing of the output reaches the daemon) rest on `/dev/null`, which their steps keep.
- Case 20 of 120 (a stop request at once) rests on the order of 120 R2 and on the first look of R5. For a step without a log file the wrapper creates nothing between the listeners and the shell, and D5 keeps the wrapper the only task of its runtime.

No frozen case and no frozen harness line would have to change for this design, the gates of case 58 and the child of case 134 included (8.3, XL11); nothing is asked of the main session here.

The new tests are new files only: the two targets `tests/acceptance/tests/wrapper_logs_pure/**` and `tests/acceptance/tests/wrapper_logs/**`, each with its own `main.rs` and its own `support.rs`. They do not include the `support.rs` of `wrapper_run`. `tests/acceptance/Cargo.toml` needs no change: `pero-wrapper`, `pero-contracts`, `pero-platform` and Tokio with `macros` and `rt` are there, and Cargo finds a folder with a `main.rs` under `tests/` by itself.

## 9. Files and dependencies

The task owns the crate `pero-wrapper` and may touch:

- `crates/pero-wrapper/src/**` and `crates/pero-wrapper/tests/fixtures/**`. The developer chooses the modules; Y4 and Y5 fix what must be separable. The unit tests of 120 stay, as they are or adapted to a private function that changed its signature; none is removed.
- `tasks/121-wrapper-logs/**`, and the section `## 121-wrapper-logs` of `docs/open-questions.md`.
- The acceptance test author only: the two new folders of 8.5.

It does not touch `crates/pero`, the contracts, the platform crate, any other crate, any manifest or `Cargo.lock`. **The engine stub in `crates/pero/src/engine.rs` needs no change**: it calls `StepStart::new` and `env`, which stay.

Dependencies: none is added, and no feature is turned on. `crates/pero-wrapper/Cargo.toml` already has Tokio with `process` (the pipes of a child), `io-util` (reading them, and `tokio::io::duplex` for the unit tests of Y4) and `macros` (`select!`), `pero-contracts` (the format of 015), `log` and `thiserror`. The platform crate offers nothing for pipes and needs nothing: no platform task is proposed.

## 10. Notes for other tasks

The main session passes these on.

- **112-state-logs: what a reader can rely on while the file grows.**
  - A file that has the name of the log always begins with the complete header (G2). The state of 015 F7.1, a file without its header, does not occur with this writer; 013 B13 still says what it gives.
  - The file only grows, by whole entries, one write per read of the wrapper (G5, O4). The bytes after the last line feed are an entry that is being written (G9, 015 F4). **Interim (123):** until 123 the file is never replaced; with 123 it is, as 015 F7.4 says, so read through one handle per request already now (015 F8.1).
  - Once the result file of the attempt exists, the log is complete and never changes (H5). While it does not exist, more may come, also when the step state already shows an end.
  - A line is in the file when it has ended, has filled an entry, or its stream has ended (V5). Up to `Mask::longest()` bytes at the end of a stream are held back while they may begin a value (M5). So the end of the log can lag behind what the command has written, by less than one entry and the longest value. Where the wrapper cut a stream off (H3), the log ends in front of the bytes that were held: it then shows less than the command wrote, and never a part of a value.
  - The times are those of the reads: equal for the entries of one read, in the order of reading within one stream, and not sorted between the streams. They go back only when the clock of the machine was set back.
  - A log file can be missing after the attempt has ended in two cases: the result is `not_started` with a text that begins with `cannot create the log file`, or the step was started without a log file, as the engine stub does until 200.
  - A log file is also missing while an attempt is starting: between the moment at which the daemon writes the step state and the moment at which the wrapper has created the file, which comes after its listeners (G6). And it stays missing, with no result either, when SIGTERM ended the wrapper before it could listen (G6, 120 R3). So a reader treats the missing log of an attempt that has not ended as a log without entries, not as an error.
  - A file named `.attempt-<n>.log.tmp` is not a log (G1). 110 lists no name that starts with a dot.
  - A text can hold `***` where a value was masked, U+FFFD where the command wrote bytes that are not UTF-8, a carriage return at its end for a command that writes CR LF, and any control character (D12).
- **122-wrapper-grace-group.** The capture reads through the whole stop sequence, whatever the sequence waits for (O3), and its bound starts at the collection of the shell, wherever 122 puts that moment (H3). No signal is ever sent because of a pipe, and a pipe says nothing about the group (120 D4). The wait of H7 and the poll on the clock that 122 adds are separate waits on the same clock. No acceptance case of this task stops a step in which a process outlives the shell (XL5), so 122 has no frozen test of 121 to change; unit tests that script such a stop are not frozen. With 122, `ended_at` of a stopped step can be as late as the end of the grace, and the capture then ends at most `LOG_DRAIN` after it. Between two reads of one pipe the wrapper looks at everything the stop sequence waits for (O7); the question of 017 that 122 adds is one more such look.
- **200 to 203, run engine.**
  - Call `StepStart::log_file` for every attempt, with `AttemptFiles::log_file` of 110; the step folder exists before the wrapper starts. A step without it has no log, and 013 B13 then answers `not_found` for its log.
  - Call `StepStart::mask` with the values of the one `fetch` for that step (132, section 10), each handed over with `expose()`: exactly the secret values that the step itself receives in its environment, and no other. The mask is an oracle for whoever can read the log: a command that prints guesses and looks for `***` in its log learns every value of its mask, so a value that the step does not hold must not be in it. And every value of the mask lives in the memory of the wrapper, which is the parent of the step. Give the values in the same way for a hook or a notification command that runs through the wrapper. The wrapper masks exactly these values and nothing else (limit LIM4). An empty value is ignored (M1); the provider of 132 never gives one.
  - The daemon calls none of `Mask`, `MaskStream`, `LogEncoder` and `LogFile`, and it never writes into a step log: the wrapper is the one writer of that file (D17, Y9).
  - A result `not_started` whose text begins with `cannot create the log file` means that nothing ran (J1). Treat it as every `not_started`.
  - The wrapper process can end up to `LOG_DRAIN` after `ended_at`, when the command left a process behind that holds its output (H3). The result file is the sign that the log is complete (H5).
  - In a test with a clock that stands, the bound of H3 never passes: a daemon test whose step leaves a process on its output gets its result only when that process ends, unless the test moves the clock. And a test that moves the clock by a second or more at the very moment at which a step ends can cut the last lines of its log (H3, limit LIM11): wait for the result file before the clock is moved.
  - Never write a value into the daemon’s log. `Debug` of a `StepStart` is safe (I2); the environment map that the engine builds is not.
- **132, and whoever defines secrets.** This task takes plain strings, as the note of 132 for the wrapper expects: the engine hands the values over with `expose()`, `pero-wrapper` does not depend on `pero-config`, and this task does not ask for `SecretValue` in the contracts. `Debug` of a `StepStart` and of its document shows no value (I2, Y8), and the document is never passed in an argument (I1), which is what that note asks of the wrapper.
  - A value to mask is any string that is not empty; an empty one is ignored (M1). It is compared as bytes, exactly.
  - A value of the provider of the first version is one line of valid UTF-8 without a control character, with 1 to 32 768 bytes (132 E10, A12). So three things that the mask allows for do not arise with it: a value with a line feed in it, a value that ends with a line feed, and a value that is not UTF-8, which could not be a string at all.
  - For a later provider that takes a value from a file: the line feed at the end of the file must be taken away, or the value must be given both with and without it, because a value that ends with a line feed is masked only where the line feed follows. A value of several lines is masked where the output holds all of it in one piece; if each of its lines is to be masked on its own, each line is given as a value.
  - What is not masked: the value in another encoding (base64, a URL, JSON with escapes), a part of it, and a value that the command writes with other bytes in between (limit LIM4).
  - A value of one or two bytes is masked wherever those bytes occur, which makes a log unreadable (limit LIM5).
  - The mask of a value takes at most 64 bytes for each of its bytes in the wrapper of a step that has it: about 2 MiB for a value of 32 768 bytes (M9).
- **220, preflight.** `pero check` could warn about a secret value shorter than, say, 4 bytes (D10). That is a proposal, not a need of this task.
- **152 and 161, following a log.** A follower sees an entry when the wrapper has written it: a prompt or a progress line without a line feed appears only when its line ends or fills 16 384 bytes, or when the command ends (D4). Entries of one line that was cut carry `continued`. A flush of an unfinished line after a pause can be added to the wrapper later without a change of the format (D4). The text is what the command wrote after masking; what a terminal or a page does with a carriage return, with U+FFFD and with control characters is their decision.
- **212, recovery.** A wrapper that was killed leaves a log of whole entries and at most the beginning of one (G9), and no result. Its command then finds its output pipes closed and, with the default action for SIGPIPE (120 C3), dies at its next write; a command that writes nothing runs on (120 K-L5).
- **230, retention and prune.** A wrapper that died between the creation of the temporary file and the rename leaves `.attempt-<n>.log.tmp` in the step folder. Retention removes whole files (015 F7.5).
- **300-assembly.** It depends on 123, as it depends on 122: the first version is not assembled without the cap. An end-to-end test of a log through the daemon needs 200.
- **The documentation of workflows.**
  - A process that is meant to outlive its step must send its output elsewhere (`nohup job > job.log 2>&1 &`): once the wrapper has closed the pipes, a write to them fails (limit LIM6).
  - A line reaches the log when it ends (limit LIM2). Most programs buffer their output in blocks when it goes to a pipe and not to a terminal, which delays following a log far more than the wrapper does: a program that is to be followed line by line has to flush its lines, or be started so that it does, as `python -u` is.
- **For the person, with A5 of 120 and A5 of this task.** If the group of a step is to be killed after every step, also one that ended by itself, acceptance cases 67 and 68 of this task and case 16 of 120 change: all three rest on a process that a command leaves behind and that lives on.
- **The next task whose acceptance test author changes the harness.** The two comments that 120 passed on (120, section 10.1, the last point) are still out of date; this task does not touch the harness.

## 11. Split

This task is one pull request: about 800 lines of product code in one crate (the mask about 220, the encoder about 170, the file about 80, the capture and what it changes in `shell.rs`, `command.rs` and `document.rs` about 330), about 900 lines of unit tests and 1 500 to 2 000 lines of acceptance tests; design review 1 corrected the first estimate of 1 100 lines to this. Most of the acceptance tests are short tests of pure functions. The part to read with most care is the mask and the end of the capture.

With the cap it would be about 1 150 lines of product code, 1 200 of unit tests and 2 000 to 2 500 of acceptance tests, and three subjects that each need care: the mask, the end of the capture, and the drop of the middle with its positions. So the cap is split off, and design review 1 endorsed the split as it is: no further split, and it is not undone. The masking stays here, so that main never holds a capture that writes values unmasked.

### 11.1 123-wrapper-log-cap

On the board (crate `pero-wrapper`; depends on 121 and on 019-contracts-step-log-state; 300-assembly depends on it; 200 does not need it). Its line: “The size cap of a step log: past the cap the head and the tail are kept and the middle is dropped through a replacement file, with the note of 015.”

Its design is its own. What this design leaves ready for it, and proposes:

- **The limit.** Not a setting (130 D21, A13: “121 fixes its value”); the concept gives “for example 50 MB”. Proposed: a constant `DEFAULT_LOG_CAP` of 52 428 800 bytes (50 MiB), and `StepStart::log_cap(bytes)` so that tests use a small cap and a later setting has a place. The cap counts the bytes of the file.
- **What is kept.** The head is the first entries of the log up to a quarter of the cap, fixed at the first drop. The tail is the newest entries. A drop happens when an entry would take the file past the cap, and it leaves the newest entries up to a quarter of the cap; so the file moves between half the cap and the cap, and each drop copies at most half the cap, once per half a cap of new output.
- **How.** As 015 F7.4 says: the new file is written whole under the name `.` + file name + `.tmp` in the same folder, which is the name that G1 already uses, with a header that names the position of the note, the head copied from the old file, one note with the cumulative numbers (015 F6.4), and the tail copied from the old file; then one rename, and the wrapper appends to the new file. The tail is never held in memory: it is in the file, and it is copied in blocks. A reader that holds a handle goes on seeing the replaced file whole (015 F8.1), so nothing that a follower reads is rewritten.
- **The interface of this task is enough.** `LogFile::append` takes whole entries, each ending with its one line feed, so `LogFile` can count entries and bytes and can find the borders of the head and the tail in its own file. The time of the note can be the time of the entry that caused the drop, which stands in the first 24 bytes of that entry. 123 adds a second way to create a `LogFile`, with a cap, and changes no signature of this task.
- **The step result.** 123 sets the member that 019 adds, when the wrapper gave the log up (J3): it changes that very code, the path of a failed append, and a drop of the middle adds one more write that can fail. The header of the log already says whether it has a note, so the member need not repeat that.
- **Tests.** Almost all without a process, through `LogFile` with a small cap: files byte for byte before and after a drop; positions with `LogMap` (015 F5); a handle that was opened before a drop; the three tests that 015’s design review 2 (finding 2) asks of the writer for F7.4.

Until 123 is merged: **Interim (123)**, limit LIM1. No acceptance test of this task asserts the interim (XL6).

### 11.2 019-contracts-step-log-state

On the board, a contracts task (crate `pero-contracts`; no dependency on this task; 123 depends on it). It is no split of this task: it is in another crate and has another owner. It follows from finding F3 of design review 1 (D15).

- **What it adds.** One optional member of `pero_contracts::state::StepResult` that the wrapper sets when it gave up the log of the attempt, and that is absent for a log that was written whole. By the rules of the contracts it is an `Option` that is left out when empty, so every result file that exists stays valid, and a wrapper of this task, which never sets it, writes the results it writes today.
- **Why.** Without it a client of the API cannot tell a log that stops in the middle from a complete one (D15, limit LIM13).
- **Who sets it.** 123-wrapper-log-cap. Nothing of this task changes when 019 is merged: J1 to J5 stay, and no frozen case of this task reads the member.
- **Left to 019:** the name and the form of the member, for example whether it names the reason, and what 013 shows of it to a client.

## 12. Known limits

- LIM1. **Interim (123): a log has no cap.** A command that never stops writing fills the disk of the data root. 123 ends this, and the first version is not assembled without it.
- LIM2. A line that has not ended is not in the file, and neither are the bytes that the mask holds back. A follower sees a prompt, or a progress line that is redrawn with carriage returns, only when the line ends, fills an entry, or the command ends (D4). Such a line is bounded in size and not in time: it is lost when the wrapper dies (LIM7), and it carries the time of its end, which hides when a command that hangs printed its last words. A flush after a pause can be added later (D4).
- LIM3. A stream that ends inside a value leaves the beginning of that value in the log, as 015 F6.8 allows: the pipe is at its end, so the command wrote only a part and nobody completed it. This holds for a real end only. Where the wrapper cuts a stream off itself, at the bound of H3 or after a read that failed, the bytes that the mask held back are dropped and no beginning of a value is left (D19, M6).
- LIM4. Only exact occurrences are masked. A value in another encoding, a part of a value, a value that the command writes in pieces with other bytes in between, and a value of which one part goes to standard output and the other to standard error are not masked.
- LIM5. A value of one or two bytes is masked wherever those bytes occur (D10).
- LIM6. A process that the command left behind, and that still writes to the output it inherited, finds the pipe closed once the capture has ended: it gets SIGPIPE or the error EPIPE at its next write. What it writes after the bound of H3 is in no log. With `/dev/null`, as in 120, such a process could write for ever.
- LIM7. When the wrapper is killed, what it held in memory is lost: per stream the unfinished line, at most one entry, the bytes held back by the mask, and what was still in the pipes. The command then finds its pipes closed (section 10, 212).
- LIM8. A slow disk slows the command down (O8), and it holds the stop sequence up: the wrapper writes the entries of a read in place (D5), so while a write to the log file blocks, the wrapper looks at nothing else, and a termination signal, a kill or the end of the grace is late by that long (O7).
- LIM9. Nothing is flushed to disk (D14): after a crash of the machine a log can be short, empty or missing.
- LIM10. The order between the two streams is the order in which the wrapper read them. A command that writes to both without a pause can find its lines in another order than it wrote them; the time of an entry is the time of its read, not of its write.
- LIM11. When the bound of H3 passes while a process still writes, what the wrapper had not read by then is lost, and with it the bytes that the mask held back and a character that was not complete (D19). What the pipes held when the shell ended is read within the bound unless the machine stood still for a second.
- LIM12. A log is text. Output that is not UTF-8 is not kept byte for byte (D12).
- LIM13. A log whose writing failed ends where the failure left it. The daemon’s log says why (J3), and the step result names such a log with `log_stop` (J5). A client of the API cannot tell it from a complete one until 024-contracts-attempt-log-stop is merged and the engine copies the member into the step state (019, section 3 and assumption A4; D15). (Text of 123: the step result in the second sentence, and the end of the third, which read “until 019 and 123 are merged (section 11)”.)
- LIM14. A command that writes `***` itself cannot be told from a masked value.
- LIM15. The limits of 120 stay, K-L13 among them: a wrapper under test that hangs is ended by nothing.
- LIM16. **A machine that gives small pipes.** XL3 rests on an empty pipe that takes 65 536 bytes without a reader, which is what both systems give. A system can give less: Linux gives a user who holds more pipe memory than `pipe-user-pages-soft` allows pipes of one or two pages (`pipe(7)`), and macOS stops growing a pipe when the pipe memory of the whole system is used up. On such a machine LONG, with its 20 001 bytes, and a round of BIG can block in a write under a wrapper that does not read. The blocked shell then lives exactly as long as the hung wrapper of K-L13: it ends when a person ends that wrapper, because the pipe is closed then and the shell dies of SIGPIPE. XL7 records it, with the id of the wrapper that holds it. A wrapper that reads, which every wrapper that passes the unit tests does, never lets it come to that.
- LIM17. **A descriptor that the daemon was started with.** The wrapper closes in the shell what it opened and what the launcher gave it (O2). A descriptor above 2 that the daemon process inherited open from whatever started it, and that is not marked to be closed in a new program, passes through the wrapper to every step, as it did in 020 and 120: `std` does not close what it does not know, and closing every unknown descriptor needs the platform crate. A daemon that runs as a service is started with the three standard descriptors alone. Acceptance case 134 therefore compares with what the test process itself hands to a child.

## 13. Assumptions

Recorded in `docs/open-questions.md` under `## 121-wrapper-logs`.

- A1. Pipes only for a step that names a log file; a step without one keeps `/dev/null` (D1).
- A2. The order is text, mask, cut (D2).
- A3. The time of an entry is the clock at the read that completed it (D3).
- A4. Entries are written when they are complete, in the order of completion; a line without its end is not written on a pause, so it is bounded in size and not in time (D4, LIM2). **For the person.**
- A5. The capture ends with the pipes, or one second on the clock after the shell was collected; a process that still holds a pipe is not signalled and finds it closed later (D6, LIM6). **For the person**, together with A5 of 120: if the group is to be killed after every step, cases 67 and 68 of this task and case 16 of 120 change.
- A6. The log file is created through `.name.tmp` and one rename, after the listeners and before the command, and replaces a file of that name (D7).
- A7. The values to mask travel in the private document on the standard input of the wrapper (D8).
- A8. The union of all occurrences is masked, one `***` per run (D9).
- A9. Every value that is not empty is masked, however short; an empty value is ignored (D10). **For the person.**
- A10. Bytes that are not UTF-8 become U+FFFD; a carriage return and control characters stay; a last line without a line feed is an entry (D12).
- A11. A log that cannot be created means `not_started`; a log that cannot be written any more is given up, and the step goes on (D13). **For the person**, with A13.
- A12. Nothing is flushed to disk (D14).
- A13. In this task the step result says nothing about the log, so a client cannot tell a log that stops in the middle from a complete one; 019-contracts-step-log-state adds the member and 123 sets it (D15, section 11). From the merge of 123 the result file says it; a client of the API can tell only once 024-contracts-attempt-log-stop is merged and the engine copies the member (019, assumption A4). **For the person.** (Text of 123: the second sentence.)
- A14. The size cap is the task 123, with a constant of 50 MiB and a quarter each for the head and the tail; until then a log has no cap (D16, section 11). **For the person.**
- A15. At the real end of a stream the bytes that the mask held back are written as they are, as 015 F6.8 says. Where the wrapper stops reading a stream that has not ended, at the bound of A5 or after a read that failed, they are dropped, so that no leading part of a value reaches the file (D19, M6, H3, LIM3). **Decided by the main session in place of the person, who can overturn it.**
- A16. `Debug` of a `StepStart` shows no value (D18).

## 14. Unverified

The mask, the conversion to text and the cut were tried with a throwaway program of pure functions on macOS, `target/design-121/proto.rs` (`notes.md` has what it showed): the streamed mask against the definition of M2 in 947 904 cases, the streamed conversion against `String::from_utf8_lossy` in 601 846 cases, the whole encoder against V1 to V4 in 40 000 cases, the table of M3, the borders of an entry, and the cost. In iteration 2 a second program of the same kind, `target/design2-121/proto2.rs`, tried what that iteration added: the mask that is cut off against M6 at every position of 20 000 streams (295 675 looks), also against the stronger sentence that no byte of an occurrence of the whole stream was appended as it is; the encoder that is cut off against V12 in 468 654 cases; what the new and the changed cases expect (130, 132, 133, and unit cases 85 and 88); the value of case 133 at all 276 pairs of cuts; and case 33 as it is described now. Not verified:

- U1. **Everything with a real wrapper and real pipes.** No wrapper was started for this design. From reading: `std` and Tokio open the pipes of a child and files so that a started program does not inherit them, which case 134 now checks for the descriptors 3 to 9; a pipe ends when its last writer is gone. A read of a child’s pipe in Tokio gives way to the other branches of a future after a number of reads; O7 and H3 do not rest on that, because the wrapper itself looks between two reads. The acceptance tests are the first run. The developer runs cases 51, 54 and 68 before the rest, and case 58 only when the unit cases 83 to 89, 135 and 136 are green: a capture that reads badly should fail there, in the process, before a real command meets it.
- U2. **The first look of 120 R5 with a capture in the same future.** Code review 2 of 120 showed it for a wrapper that is the only task of its runtime. D5 keeps that condition; that the capture changes nothing else in it is from reading. Case 66 here and case 20 of 120 run it.
- U3. **The bound of H3 on the clock file.** A pending sleep of the file clock reads the file a hundred times a second (014); the case that moves the clock at every look (8.2) was not run.
- U4. **Linux.** Nothing of this design was run on Linux. The pull request check is the first run there. That an empty pipe takes 65 536 bytes on Linux is from `pipe(7)` (“the pipe capacity is 16 pages”), not measured.
- U5. **The cost in the product.** The numbers in `notes.md` are those of the prototype, whose automaton keeps a list per state: 46 to 300 MiB per second on one core, and 72 bytes of memory per byte of a value in its worst case. The bound of M9, 64 bytes, asks for flat tables, which the prototype does not have: 48 bytes per byte of a value with numbers of 64 bits and 24 with numbers of 32 bits are counted from the states and the edges of the prototype’s automaton, not measured in a program that has such tables.
- U6. **The commands.** The commands that are stopped (cases 63 to 65) are the commands SLEEP, TRAP and STUBBORN of 120 with an `echo` added. The commands of 120 were run under `/bin/sh` and `/bin/dash` of macOS by its designer; the versions with the `echo` were not run, because this session sends no signal. BIG was run under both shells with every file of its gates already there and its output sent to files: 90 320 bytes to standard error and 91 520 to standard output, the same under both; and once with a budget of no rounds and no file, where it left with the code 9 after its first round. It was not run with a gate that waits, and not against a pipe. FDS was run under both shells, with no descriptor open and with 3 and 5 open on purpose.
- U7. **How much a pipe takes.** On this Mac (Darwin 27.3.0) an empty pipe took 65 536 bytes without a reader, in writes of 1, 512, 4 096, 8 440, 11 290, 16 384, 20 001 and 65 536 bytes alike, and one write of 20 001 bytes was taken whole. It was measured in one process, with writes that do not block (`target/design2-121/pipe_size.py`); no shell was blocked on purpose to see it. The Linux number is U4.
- U8. **What a test process hands to a child.** In this session a child of the shell inherited no descriptor from 3 to 9. Whether a test binary under `cargo test` hands one on, on this Mac or on the Linux runner, was not looked at; case 134 does not depend on it, because it compares with a child that the test starts itself. From reading `std`, not measured: on macOS a new pipe is created by one call and marked as not inherited by a second one, so in a process with several threads, which a test binary is, a child that another thread starts between the two calls inherits that pipe. That is why case 134 takes its comparison a second time when the first one fails. The wrapper has one thread (Y1), so nothing of the kind happens inside it.
