# 123-wrapper-log-cap: the size cap of a step log

Design iteration 2. Crate: `pero-wrapper`. Depends on 121-wrapper-logs and 019-contracts-step-log-state, both merged; it stands on the wrapper as 122-wrapper-grace-group left it. 300-assembly depends on this task.

Iteration 2 changed no decision, no statement of what the product does and nothing of the interface. It settled one contradiction between case 22 and XC1 that the acceptance test author found, by taking the call `.timeout(…)` out of case 22, and it corrected texts that design review 1 marked as inexact. `notes.md`, “Design 2”, lists every changed sentence. No frozen test line changes with it.

Task 124-wrapper-links changed how the temporary file of a drop is opened: it is always a file that the drop creates itself, and what has the temporary name and is no folder is removed first and is never opened, emptied or written. Changed: step 2 of CR1; CR7; CE5; CL9; the second sentence of CY3. The old and the new text of each stand in section 7.1 of `tasks/124-wrapper-links/spec.md`, and section 7.2 of that specification lists what else of this file the change touches. This file holds the new text, and it holds from the merge of 124.

**Read section 8 first if you are going to run anything of this task.** The wrapper sends signals to process groups. Section 6 of the 120 specification (X1 to X11), section 7 of the 121 specification (XL1 to XL11) and section 6 of the 122 specification (XG1 to XG11) bind every session that designs, tests, reviews or changes the wrapper, and section 8 here adds to them. This task changes no line of the code that signals.

References in this text: “121 G4” is statement G4 of `tasks/121-wrapper-logs/spec.md`, “015 F7.4” is statement F7.4 of `tasks/015-contracts-log/spec.md`, “019 M1” one of `tasks/019-contracts-step-log-state/spec.md`, “112 N13” one of `tasks/112-state-logs/spec.md`, and so on. A statement without a task number is one of this specification.

## 1. Scope

The board line: “Split from 121 by its design, endorsed by design review 1 (it must be on the board before 121 merges, and 300 depends on it): the size cap of a step log with head and tail; it also sets the member of 019 when the wrapper gave up the log. By 019 design review 1: it sets the member in the `command.rs` literal, tests a failed append together with a result that is still written, and rewords J5, D15, LIM13 and A13 of 121.”

The concept, “Logs”: “The log size of one attempt is capped, for example at 50 MB. Past the cap the head and the tail are kept and the middle is dropped, with a note of how much was skipped.”

Task 121 left a wrapper whose log grows without a limit (its limit LIM1), and task 019 left a member of the step result, `log_stop`, that no code sets (019 M6). This task ends both interims.

In scope:

- The cap: where its value comes from, its bounds, and how it reaches the wrapper process.
- What the log file holds past the cap, byte for byte: the head, the note of 015, the tail.
- How the middle is dropped: a new file under a temporary name and one rename (015 F7.4), with the tail copied from the file and never held in memory.
- What a reader sees while this happens, and what is left when the wrapper is killed in the middle.
- When the wrapper gave the log up, and the member `log_stop` of the step result that says so.
- The rewording of the statements of 121 that the member makes untrue (section 7).

Out of scope:

- **The format.** The header, the note, positions and `LogMap` are 015 and are used as they are. This task changes no contract.
- **Reading a log** (112, merged) and what the API and its clients show of a note (151, 152, 153, 161). Section 11 has notes for them.
- **A setting for the cap.** The cap is a constant in the first version (decision CD1). A setting would be a task of `pero-config` and of the engine; section 11 names it.
- **Carrying `log_stop` to a client of the API.** That is 024-contracts-attempt-log-stop and the engine (019, section 12).
- **The stop sequence, the capture, the mask and the encoder.** They work as 120, 121 and 122 say. The capture gains one thing: it tells its caller whether the log was given up.

## 2. Decisions

Each decision names what it follows from. A decision that the concept does not cover is an assumption: it has a number in section 13 and an entry in `docs/open-questions.md`.

- **CD1. The cap is a constant of 50 MiB, and a step can be started with another one.** `DEFAULT_LOG_CAP` is 52 428 800 bytes. The concept gives the cap as an example, “for example at 50 MB”, and does not list it among the settings; 130 decided that it is no setting and that this crate fixes the value (130 D21, A13). `StepStart::log_cap` gives one step another cap: the tests need a small one, and a later setting needs a place to enter. The engine of the first version does not call it. The value travels in the private document on the standard input of the wrapper process, as every other value of a step does (`CLAUDE.md`, “One binary and the wrapper”); it is no secret, and it is in no argument either. Assumption CA1.
- **CD2. A cap is at least 64 KiB and at most 64 MiB, and a value outside is taken as the nearest bound.** The upper bound is 112 N13: one call of the log reader looks at 64 MiB of a file at most (`pero_state::LOG_SCAN_LIMIT`), so a log that is never above that is never cut. The lower bound is what the arithmetic of CF6 needs, with room: below 33 066 bytes an entry of the largest size might not fit behind the head, the note and the tail; 65 536 is the size of one read. A value outside the bounds is not an error: a cap is a safety bound, not a meaning that a step depends on, and a refusal would add a way for a step not to start. Whoever makes the cap a setting validates the range there. Assumption CA2.
- **CD3. The cap counts every byte of the file.** The header, the note and the entries all count, and the file that has the name of the log never has more bytes than the cap (CF6). So “at most 50 MiB per attempt on disk” is a statement about files that an operator can check with `ls`, and the bound of 112 is kept without arithmetic.
- **CD4. The head is the first quarter of the cap, fixed at the first drop; the tail is what stands in the last quarter of the cap when a drop is needed.** With C the cap and Q a quarter of it: the head is the longest run of the first entries that has at most Q bytes. A drop is made when an entry would take the file past C; it keeps the head and the entries that begin at C − Q or later in the file, and drops everything between. So the file moves between about half the cap and the cap, the end of the log is always there, and a drop copies at most half the cap about once for every half cap of new output: one byte copied for a byte logged. 121 proposed exactly this (its section 11.1 and A14). Assumption CA3.
- **CD5. The cut falls on entries, never inside one.** Only whole entries are dropped, as one run of neighbours (015 F6.3). An entry is one line of output, or one part of a line that was longer than an entry holds; so a long line can lose some of its parts, and a kept part that continued a dropped one keeps its `+` (015 F6.7).
- **CD6. The mark is the note of 015, and a step cannot write one.** The dropped middle is named by one line with the marker `gap` in bytes 25 to 27, which carries the number of bytes and of lines dropped since the log began (015 F6.4), and by the header, which names the position of that line (015 F6.2). The text that a command writes always stands behind the marker `out` or `err`, from byte 29 on, also when it looks like a note or like a whole log line (015 W2, R5). And a reader finds the note only where the header says, never by its looks.
- **CD7. The cap works behind the mask, on entries that are already written.** The order of 121 stays: text, mask, cut into entries (121 D2), and then the file. `LogFile` gets encoded entries, in which every value is already `***`, and a drop removes whole entries and adds only the note. So no drop can leave a value, or a part of one, that the file did not hold before; and the bytes that the mask holds back are in the encoder, in front of the file (015 F6.8). The note always stands between the head and the tail, so the last entry of the head and the first of the tail never read as neighbours.
- **CD8. The middle is dropped by a replacement: a new file under the temporary name, and one rename.** As 015 F7.4 says and as the design rules ask for every file that is rewritten (“Writes go through a temporary file and a rename. No locks”). The new file is written whole under `.` + file name + `.tmp` in the same folder, the name that 121 G1 already uses and that 112 never reads (112 FI3), and gets the name of the log by one rename. The head and the tail are copied from the file that is being replaced, in blocks of at most 65 536 bytes: the tail is on disk already and is never held in memory. `pero_platform::write_atomic` is not used, because it takes the whole content as one buffer.
- **CD9. `LogFile` reads its own file through the handle it writes with.** The handle is opened for reading and writing, and the copy reads at given offsets with `std::os::unix::fs::FileExt`, so the place of writing never moves and the path is not opened a second time: the bytes come from the very file that this value wrote, whatever has the name by then.
- **CD10. A drop runs in place, in the one future of the wrapper.** No thread and no task is started (121 D5, Y1). `CLAUDE.md` asks for a blocking thread for work that blocks for long; a drop at the default cap copies 25 MiB that were written moments ago and took 6 to 9 milliseconds on the design machine (`notes.md`), once per 25 MiB of output, and a second thread in the wrapper would undo what 121 D5 rests on, the wrapper as the only task of a process with one thread. The price is in limit CL2. Assumption CA15.
- **CD11. The time of the note is the time of the entry that made the drop necessary.** 015 says that the note carries the time at which the wrapper wrote it (L16). The wrapper reads the clock once per read and writes that time into every entry the read completes (121 D3); the drop happens while those very entries are appended, so the time of the entry that did not fit is the time of the drop on the wrapper’s clock. `LogFile` therefore needs no clock: it takes the time from the entry (`CLAUDE.md`, “Clock”: code that only needs a time is given the time). Assumption CA4.
- **CD12. `LogFile` keeps numbers, not entries, and checks only what it cannot work without.** It counts bytes and line feeds as entries pass and remembers one offset, so a drop needs no pass over the middle and nothing in memory grows with the log. It checks that what it is given ends with a line feed and that no entry is longer than 015 allows, because the bound of CF6 rests on that, and that the entry which causes a drop is a line of output, because the note takes its time from it. It is not a validator of the format: the encoder writes only entries that 015 accepts (121 V11).
- **CD13. A drop that fails gives the log up.** The file that has the name is then untouched and whole, and nothing more is written to it: the wrapper does not grow it past the cap, does not try the drop again at every later entry, each try a copy of megabytes on a disk that has just refused one, and does not stop the step (121 D13). Such a log holds the beginning of the output up to the cap and no tail; the step result says that it was given up (CD14). Assumption CA5.
- **CD14. `log_stop` is `write_failed` exactly when a call of `LogFile::append` failed.** That is the one moment from which the wrapper writes nothing more to the log (121 J3), whatever made the call fail: a write, or the replacement. Nothing else sets the member, and a log with a dropped middle is not given up (019 M1 to M5, D5).
- **CD15. A failed replacement is its own error, `LogFileError::Replace`.** The daemon’s log then says which of the two things failed. Error enums of the workspace are not `#[non_exhaustive]`, so that a new variant breaks every `match` that must handle it (`CLAUDE.md`, “Errors”): the two places in the crate that take the error apart are changed with it, and the one frozen test that matches on the error has an arm for the rest (section 9.4).
- **CD16. Nothing is flushed to disk**, as in 121 (its D14): not the new file before the rename, not the folder after it. After a crash of the wrapper alone the name leads to a whole version (CV6); after a crash of the machine a log can be short, old or unreadable (limit CL6). Assumption CA6.
- **CD17. The wrapper writes no line to the daemon’s log for a drop.** The log of the step says it itself, in its header and its note, and a step that writes much would add a line for every half cap of output. A failure is logged, once (121 J3).
- **CD18. One pull request, no change outside the crate, no frozen test changed.** Section 10 has the size, section 9.4 the frozen tests.

Rejected:

| Idea | Why not |
| --- | --- |
| Keep the tail in memory and write it at the end | Up to a quarter of the cap in every wrapper: 12.5 MiB per running step, against a budget of 30 MB for the whole daemon. And a wrapper that is killed would leave a log without its end |
| Two files, a head file and a tail file that is rotated | One log is one file in 015, 110 and 112; a reader would have to join two files that change at different moments |
| Overwrite or cut the file in place | 015 F7.2: no byte that is in a file is ever changed or removed. A reader that holds a handle would see offsets move |
| Punch a hole into the middle | Not on both systems in `std`; the offsets of the tail would no longer be those of 015 |
| Drop in pieces, a block per pass of the capture | The new file must be whole before it gets the name, so the pieces would have to go to the temporary file while entries arrive for the old one: two files to keep in step for a copy of milliseconds |
| `spawn_blocking` for the copy | CD10 |
| Count the dropped lines by reading the middle at a drop | Half the cap read for a number that can be counted as the entries pass (CD12) |
| The cap counts only the bytes of entries | CD3 |
| Refuse a cap outside the bounds | CD2 |
| Try the drop again after a failure, or go on appending past the cap | CD13 |
| A clock in `LogFile` for the time of the note | CD11 |
| Open the path again to read the head and the tail | CD9 |

## 3. The cap at a glance

`C` is the cap, `Q` is `C / 4` with the division of whole numbers, `H` is the length of the header.

```
The file before a drop: at most C bytes, and the next entry e does not fit.

0     H                                                   C − Q                 C
├─────┼──────────────┬────────────────────────────────────┼──┬──────────────────┤
│ hdr │ head (≤ Q)   │ middle                             │  │ tail             │   + e
└─────┴──────────────┴────────────────────────────────────┴──┴──────────────────┘
                      dropped: every entry between the head     kept: every entry that
                      and the first one that begins at          begins at C − Q or later
                      C − Q or later

The file after the drop: a new file that took the name by one rename.

├──────────────┼──────────────┬──────┬──────────────────┬───┤
│ hdr gap=G    │ head         │ note │ tail             │ e │   at most C/2 + 119 bytes and e
└──────────────┴──────────────┴──────┴──────────────────┴───┘
```

After a drop the file grows again by appends until the next entry does not fit; the next drop keeps the same head, counts what it drops into the same note, and keeps the entries that then begin at `C − Q` or later.

## 4. Interface

Everything of 120, 121 and 122 stays as it is, with the same signatures and the same traits. This task adds what follows. The crate root exports every public item named here, and the comments in the code blocks are the documentation of the items.

### 4.1 Constants

```rust
/// The cap of the log of a step that was given none: the most bytes that the log file of
/// one attempt has. 50 MiB.
pub const DEFAULT_LOG_CAP: u64 = 52_428_800;

/// The smallest cap. A smaller value is taken as this one.
pub const MIN_LOG_CAP: u64 = 65_536;

/// The largest cap, 64 MiB: what one call of the log reader of the state store looks at
/// (`pero_state::LOG_SCAN_LIMIT`). A larger value is taken as this one.
pub const MAX_LOG_CAP: u64 = 67_108_864;
```

`pero-wrapper` does not depend on `pero-state`, so `MAX_LOG_CAP` is written as a number. An acceptance test holds the two together (test case 1).

### 4.2 What the daemon gives a step

```rust
impl StepStart {
    /// The cap of the log of the attempt, in bytes: the log file never has more. Past it
    /// the wrapper keeps the head and the tail of the log and drops the middle. A value
    /// below `MIN_LOG_CAP` or above `MAX_LOG_CAP` is taken as that bound. Without this call
    /// the cap is `DEFAULT_LOG_CAP`. It has no effect without `log_file`.
    pub fn log_cap(self, bytes: u64) -> StepStart;
}
```

The last call wins. `StepStart` stays `Debug`, `Clone`, `Send` and `Sync`.

### 4.3 The file

```rust
impl LogFile {
    /// Creates the log file at `path` with its header and nothing else, with the cap
    /// `DEFAULT_LOG_CAP`. Unchanged from 121.
    pub fn create(path: &std::path::Path) -> Result<LogFile, LogFileError>;

    /// As `create`, with the cap `cap`: the file at `path` never has more bytes. A value
    /// below `MIN_LOG_CAP` or above `MAX_LOG_CAP` is taken as that bound.
    pub fn with_cap(path: &std::path::Path, cap: u64) -> Result<LogFile, LogFileError>;

    /// The cap of this log, after the bounds were applied.
    pub fn cap(&self) -> u64;

    /// Appends `entries`, which are whole encoded entries as `LogEncoder` writes them, to
    /// the log. An entry that would take the file past the cap is written after the middle
    /// of the log was dropped: a new file with the head, a note and the tail takes the
    /// place of the file, and the entry is appended to it. After an error this value
    /// writes nothing more.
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
    /// The bytes could not be appended. `path` is the path that the file was created with.
    #[error("cannot write to the log file {}", path.display())]
    Append {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// The middle of the log could not be dropped: the new file could not be written or
    /// could not be given the name of the log. `path` is the path that the file was created
    /// with; the file that has that name is untouched.
    #[error("cannot drop the middle of the log file {}", path.display())]
    Replace {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
}
```

`create` and `append` keep their signatures, `LogFile` stays `Debug`, and `LogFileError` stays `Send + Sync + 'static`. `Create` and `Append` keep their fields and their messages; `Replace` is new. The messages are part of the interface. No error ever holds a byte of the output.

### 4.4 The document between the two ends

Private to the crate, as in 020, 120 and 121. It gains one member; `deny_unknown_fields` and the other members stay. A test outside the crate never writes or reads it.

| Member | Type | Written | Read |
| --- | --- | --- | --- |
| `log_cap` | A whole number from 0 to 18 446 744 073 709 551 615 | Only when `StepStart::log_cap` was called, and then the number that was given, unchanged | Absent means `DEFAULT_LOG_CAP` |

A document of the 121 form has no such member and is read as before.

### 4.5 What does not change

`run_wrapper(args, clock, input)` keeps its signature and its exits (121, section 4.7; 120, section 4.5): code 0 when the result file is written, code 1 for a `WrapperError`, signal 15 for a stop request that came before the wrapper could listen. No failure of the log is a `WrapperError`. The result file is a `StepResult` of the contracts as 019 left it; this task changes no contract type.

### 4.6 Private parts

How the capture tells its caller that the log was given up, and how the function of `command.rs` that builds the result takes it, is the developer’s choice (CS1, CS2). The private trait of the capture for a sink (121 Y4) stays, with `LogFile` as one sink.

## 5. Behaviour

“The header” without more is the 11 bytes `pero-log 1` and a line feed. “The temporary name” of a log at `path` is `.` + the file name of `path` + `.tmp` in the folder of `path` (121 G1). “The capture”, “the shell” and “the clock” are as in 121, section 5. T0 in the examples is `2026-12-25T03:00:00.000Z`.

For `LogFile`, **an entry** is a run of bytes up to and including its first line feed; `LogFile` does not look inside it except where CE2 says. In the wrapper every entry is a line of 015 that `LogEncoder` wrote.

The letters of the statements: CK the constants, the builder and the document; CF the file under a cap; CR the replacement; CE what `append` checks, and failures; CW in the wrapper; CS the step result; CV what a reader sees; CC cost; CY the discipline of the code.

### 5.1 The constants, the builder and the document

- CK1. `DEFAULT_LOG_CAP` is 52 428 800, `MIN_LOG_CAP` is 65 536 and `MAX_LOG_CAP` is 67 108 864. `MAX_LOG_CAP` is not above `pero_state::LOG_SCAN_LIMIT`.
- CK2. `StepStart::log_cap(bytes)` returns the step with that cap; the last call wins. It changes nothing else of the step and may be combined with `env`, `timeout`, `grace`, `log_file` and `mask` in any order.
- CK3. The document that `Launcher::start` writes has the member `log_cap` only when `log_cap` was called, and then with the number that was given: the builder applies no bound. A `StepStart` that was never given a cap writes the document of 121.
- CK4. `log_cap` without `log_file` has no effect: there is no log.
- CK5. The wrapper reads a document without `log_cap` as a step with the cap `DEFAULT_LOG_CAP`. A `log_cap` that is not a whole number in the range of 4.4, or an unknown member, fails the reading of the document as before (`WrapperError::Input`).
- CK6. For a step with a log file the wrapper creates the log with `LogFile::with_cap` of the path and of the cap of CK5, at the place in the order that 121 G6 gives `LogFile::create`. Everything else of 121 G6 and G7 holds.
- CK7. The `Debug` text of a `StepStart` still holds no value of the environment and no value to mask (121 I2). It may show the cap.

### 5.2 The file under a cap

`C` is the cap of the `LogFile` (CF1), `Q = C / 4` with the division of whole numbers, and `T = C − Q`. The entries that were appended to one `LogFile` so far, over all calls and in their order, are e1, e2, …; `n(i)` is the number of bytes of entry i with its line feed, and its position is `p(i) = n(1) + … + n(i − 1)` (015 F2). `F(k)` is the file that has the name of the log once entry k is written; `F(0)` is the file after its creation.

- CF1. `LogFile::with_cap(path, cap)` creates the file exactly as 121 G1 to G3 say for `create`, the errors included. Its cap `C` is `cap`, or `MIN_LOG_CAP` when `cap` is smaller, or `MAX_LOG_CAP` when `cap` is larger. `LogFile::create(path)` is `LogFile::with_cap(path, DEFAULT_LOG_CAP)`. `cap()` returns `C`.
- CF2. `F(0)` is the header, 11 bytes.
- CF3. **An entry that fits is appended.** When `F(k − 1)` has `L` bytes and `L + n(k) ≤ C`, entry k is written at the end of the same file: `F(k)` is `F(k − 1)` followed by e(k), as 121 G4 says.
- CF4. **An entry that does not fit causes a drop.** When `L + n(k) > C`, a new file takes the place of the file (5.3), and `F(k)` is, in this order:
  1. the header that names the note: `LogHeader { gap_at: Some(LogPosition::new(G)) }`;
  2. **the head**: e(1) to e(h), where h is the largest number for which `n(1) + … + n(h) ≤ Q`. h can be 0. `G` is that sum;
  3. **the note**: `LogEntry::Gap(LogGap { at, bytes, lines })`, where `at` is the time of e(k) (CE2), and `bytes` and `lines` are the bytes and the number of the entries e(h + 1) to e(t − 1), with t as in point 4;
  4. **the tail**: e(t) to e(k − 1), where e(t) is the first entry that `F(k − 1)` holds behind its head and that begins in `F(k − 1)` at an offset of `T` or more. When no entry of `F(k − 1)` begins there, the tail is empty and t is k;
  5. e(k).
- CF5. The head is the same in every version from the first drop on: h and `G` depend only on the entries and on `Q`. The entries of the head are the first `G` bytes of entries ever appended (015 F6.2).
- CF6. **The file never has more than `C` bytes.** After every call of `append` that returned `Ok`, and at every moment in between, the file that has the name of the log has at most `C` bytes. A drop always makes room: the header, the head, the note and the tail have at most `36 + Q + 83 + Q` bytes, and with an entry of at most 16 414 bytes (CE1) that is at most `C` for every cap from `MIN_LOG_CAP` on.
- CF7. Every drop drops at least one entry that the file still held. So `bytes` and `lines` of the note are at least 1, and both grow with every drop.
- CF8. Directly after a drop, before e(k) is appended, the file has at most `2·Q + 119` bytes. Before a drop it has more than `C − 16 414` bytes. So the file of a log that has been capped moves between about half the cap and the cap.
- CF9. The head holds more than `Q − 16 414` bytes and at most `Q` bytes, or is empty when the first entry alone has more than `Q` bytes. The tail that a drop keeps holds at most `Q` bytes, and more than `Q − 32 828` bytes where that number is above zero; with a small cap it can be empty.
- CF10. `F(k)` does not depend on how the entries were divided among the calls of `append`: after a call that returned `Ok`, the file is `F(k)` for the last entry k of that call.
- CF11. Every `F(k)` keeps 015 F6.1 to F6.7: at most one note; the header has `gap=` exactly when the file has a note, and the note begins `G` bytes behind the header; only whole entries are dropped, as one run of neighbours that a later drop only makes longer; the note counts everything dropped since the log began; an entry with `+` stays as it is when the entry that it continues was dropped.
- CF12. No drop changes a position (015 F5): an entry that `F(k − 1)` and `F(k)` both hold has the same position in both, every entry of `F(k − 1)` is in `F(k)` or is counted by its note, and the end of the log, `p(k + 1)`, never moves back.

### 5.3 The replacement

- CR1. A drop for entry k does, in this order:
  1. Every entry of the same call that stands in front of e(k) is written to the file, so that file is `F(k − 1)` whole and ends with a line feed.
  2. The file with the temporary name is created as a new file. What had that name and was no folder is removed first and is never opened, emptied or written (124, NF1 to NF5). (Text of 124: the whole step.)
  3. The new file is written into it whole: the header, the head, the note and the tail of CF4.
  4. One rename gives it the name of the log.
  5. From then on the value appends to the new file, and e(k) is the first thing it appends. The replaced file is never written again, and the value closes its handle on it.
- CR2. The head and the tail are copied from the file that is being replaced, through the handle that this value wrote it with. The path is not opened for reading, and the place of writing of no handle is moved. One read or write of the copy is at most 65 536 bytes. A read that gives fewer bytes than the file must still hold fails the drop (CE5) with an error of the kind `std::io::ErrorKind::UnexpectedEof`, which the code makes because the system reports none for it; it is never repeated without an end.
- CR3. `LogFile` holds no entry and nothing that grows with the log. What it knows of its file it has counted as the entries passed: lengths, numbers of entries, and one offset. A drop reads the head and the tail and nothing of the middle.
- CR4. Nothing is flushed: no step of a drop asks the system to write its buffers out, for a file or for the folder (121 G10).
- CR5. A drop reads no clock, starts no thread and no task, and waits for nothing. It is finished, or has failed, when the call of `append` returns.
- CR6. **The name of the log leads to a whole version at every moment**: until the rename to `F(k − 1)`, from the rename on to the new file with its header, head, note and tail, and after step 5 to `F(k)`. The unfinished new file has the temporary name and no other.
- CR7. A file that already has the temporary name, left by a wrapper that was killed or by anything else, is removed, and the new file is created in its place: the old one is never opened, emptied, written or used. A symbolic link, a file with another name and a named pipe at that name meet the same (124, NF3). (Text of 124: everything behind “by anything else”.)

### 5.4 What `append` checks, and failures

- CE1. Before it writes anything, `append` checks `entries`. No bytes: nothing is written and the result is `Ok`. Bytes that do not end with a line feed, or that hold an entry of more than 16 414 bytes with its line feed (`MAX_LINE_LEN + 1` of 015): the result is `Err(LogFileError::Append { path, source })` with a source of the kind `std::io::ErrorKind::InvalidInput`, nothing is written and nothing is replaced.
- CE2. The entry that causes a drop must be a line of output: `LogEntry::decode` of its bytes without the line feed gives `LogEntry::Line`, and `at` of that line is the time of the note. Otherwise the result is the error of CE1 with the kind `InvalidInput`; the entries of the call in front of it are in the file, nothing is replaced, and the temporary name is not touched.
- CE3. `LogFile` checks nothing else of what it is given. With the encoder of 121 neither CE1 nor CE2 can fail.
- CE4. A write at the end of the file that fails gives `LogFileError::Append { path, source }` with the error of the system. The file then holds some beginning of the bytes of that write, perhaps none (121 G4). That holds for an entry that fits and for e(k) of CR1, step 5; in the second case the new file already has the name.
- CE5. A failure of step 2, 3 or 4 of CR1 gives `LogFileError::Replace { path, source }` with the first error: the error of the system, the error of CR2 for a read that gave too few bytes, or the error of 124 NF4 for a folder at the temporary name. The file that has the name of the log is then `F(k − 1)`, untouched. The file with the temporary name is removed when this call created it; if that removal fails too, it stays behind, and the error is still the first one. A folder that had the temporary name is left as it was, with what is in it; anything else that had the name was removed in step 2 and stays removed (124, NF3, NF6). (Text of 124: the third source of the first sentence, and the last two sentences.)
- CE6. After a call that returned `Err`, the value writes nothing more: every later call, whatever it is given, returns `Err(LogFileError::Append { .. })` and touches no file. The kind of the source of that later error is not part of the interface.
- CE7. In every error `path` is the path that the file was created with. `Display` gives the texts of 4.3, for example `cannot drop the middle of the log file /x/attempt-1.log`.

### 5.5 In the wrapper

- CW1. The capture calls `LogFile::append` as 121 O4 and O6 say, once per read that produced entries and once where a stream ends or is cut off. The cap acts inside that call; nothing else of the capture changes.
- CW2. **Giving the log up.** When a call of `LogFile::append` returns `Err`, whichever variant, 121 J3 and J4 hold: the wrapper logs one line at the level `warn` with the path of the log, the step key and the error of the system, appends nothing more to the log of this attempt, goes on reading both pipes to the end of the capture and drops the bytes. The command is not signalled and not slowed down.
- CW3. The wrapper logs nothing for a drop that succeeded.
- CW4. A drop is part of the handling of one read. 121 O7 holds with it: between two reads of one pipe the stop sequence gets its turn, so a signal is late by the handling of one read of each pipe at most, the write of its entries and the drops that this write causes included. With a cap of 4 MiB or more, and so with the default, one read causes at most one drop: the entries of one read have at most 30 times the 65 536 bytes of a read and one entry that earlier reads began (121, section 3), 1 982 494 bytes, which is fewer than CC2 puts between two drops, 2 080 619 with a cap of 4 MiB.
- CW5. 121 H5 holds: the result is written after the capture has ended and the log file is closed, and from then on the log never changes. It then has at most `C` bytes.
- CW6. What the wrapper holds in memory for one step is the list of 121, section 3, and one more block of at most 65 536 bytes while a drop copies. Nothing of it grows with the log or with the cap.
- CW7. The daemon needs to know nothing of the cap or of a drop: not to start a step, not after its own restart, and not for the liveness check, which looks at the wrapper process alone. What a log dropped is in the log itself. The counts of CR3 live in the wrapper process and are not written anywhere else.

### 5.6 The step result

- CS1. **The wrapper gave the log up** exactly when a call of `LogFile::append` that the capture made returned `Err`: a write to the log failed (CE4), the replacement failed (CE5), or the bytes were not entries (CE1, CE2), which the encoder of 121 rules out.
- CS2. The result that the wrapper writes has `log_stop: Some(LogStopCause::WriteFailed)` when the wrapper gave the log up, and `log_stop: None` in every other case. Among the other cases: a log that dropped its middle any number of times; a step without a log file; a log file that could not be created, where `exit` is `not_started` (121 J1); a listener that could not be installed (121 J2); a shell that could not be started; a stream that was cut off after a read that failed or at the bound of 121 H3.
- CS3. The member changes nothing else. `exit`, `stop`, `started_at` and `ended_at` are what they would be without the failure (019 M4, 121 J4), `run_wrapper` returns `Ok(())` when the result is written, and the wrapper process ends with the code 0.
- CS4. The member is written with the result, once, after the capture has ended and the log file is closed (019 M5).
- CS5. On the path of 121 H8, where the system cannot wait for the shell, no result is written, and so no member.
- CS6. The log of an attempt whose result has the member is: after a failed write, as 121 G9 says, the header, whole entries and at most the beginning of one; after a failed replacement, `F(k − 1)`, a whole version of at most `C` bytes that ends with a line feed and holds the output up to the entry that did not fit.

### 5.7 What a reader sees

- CV1. Every version that has the name of the log is a file as 015 F1 to F6 describe it, with at most the beginning of one entry behind its last line feed (121 G9; 015 F4). A reader that does all the reading of one request through one handle reads one version (015 F8.1).
- CV2. A handle that was opened before a drop goes on showing the replaced file, whole. That file never changes again: not a byte of it, and not its length.
- CV3. Between two drops the file only grows at its end: no byte that is in it changes (015 F7.2).
- CV4. A position stays valid across every drop (015 F8.2). A reader that continues from a position inside the dropped part gets the note and what follows it (015 F3); a follower gets every line that was not dropped exactly once, and may get the note again with larger numbers (015 F8.3).
- CV5. A follower loses lines to a drop only when it is further behind the end of the log than the tail that the drop keeps (CF9): with the default cap, more than 13 074 372 bytes.
- CV6. **A wrapper that is killed.** At any moment of its life, also in the middle of a drop, the name of the log leads to a whole version, with at most the beginning of one entry at its end when the kill came during a write at the end. A kill between steps 2 and 4 of CR1 leaves a file with the temporary name, of at most `2·Q + 119` bytes, beside the untouched log. No result is written, as in 120.
- CV7. The file with the temporary name is never a log (112 FI3).
- CV8. A log of this writer is never cut by the reader of 112 and never gives `NoLineEnd`: its file has at most `MAX_LOG_CAP` bytes, which is `LOG_SCAN_LIMIT` (112 SC2, N13). The note is at its place in every version (112 FI6), and a drop counts every byte between the head and the tail, whatever the lines hold (112 DL3).

### 5.8 Cost

- CC1. A drop reads and writes at most `2·Q` bytes of entries, a header of at most 36 bytes and a note of at most 83: with the default cap at most 26 214 519 bytes.
- CC2. From one drop to the next, more than `C − 2·Q − 16 533` bytes of entries are appended, the entry that caused the first of the two included (CF8): with the default cap more than 26 197 867. So the bytes that all drops of a log copy are, with the default cap, less than 1.01 times the bytes of its entries.
- CC3. While a drop runs, the old file and the new one both exist: the log of one attempt takes at most `C + 2·Q + 119` bytes of disk at that moment, and at most `C` otherwise.
- CC4. Memory is CW6.

### 5.9 The discipline of the code

Checked by review (test cases of kind R) and by commands (kind C).

- CY1. This task changes no line of `sequence.rs`, `shell.rs`, `signals.rs`, `adopted.rs`, `launcher.rs`, `mask.rs` and `encoder.rs`. The code it adds names no `pero_platform::send_signal`, no `SignalTarget` and no `Signal`, builds no process id and receives no sender (121 Y3; 120 K1 to K7).
- CY2. Outside its tests the crate still starts no thread and no task (121 Y1). `LogFile` uses `std::fs`, `std::io`, `std::os::unix::fs::FileExt` and `pero_contracts::step_log`, and nothing of Tokio, no clock and no timer.
- CY3. `LogFile` never truncates a file that has the name of a log, never writes into one anywhere but at its end, and never moves the place of writing of a handle. It truncates no file at all: the file with the temporary name is always a new one (124, NF1). It calls no `sync_all`, `sync_data` and no flush to disk. (Text of 124: the second sentence.)
- CY4. The order of CR1 is in the code as it is written there: the new file is complete before the rename, the rename is the only call that gives a file the name of the log besides the one of `with_cap`, and no write to the replaced file follows it.
- CY5. `LogFile` holds numbers, a path and its one handle: no list, map or buffer that grows with the log (CR3). The buffer of the copy is at most 65 536 bytes.
- CY6. The crate holds no `unsafe`, no `cfg(target_os)` and neither of the texts `unsafe_code` and `target_os` under `src`, adds no dependency and turns on no feature; `Cargo.lock` and every manifest are unchanged.
- CY7. `log_stop` is set in the function of `command.rs` that builds the step result, from what the capture reported, and nowhere else. No path writes `Some` for a log that was not given up.
- CY8. No log line and no error of the code that this task adds holds a byte of the output of the command or a value (121 I4). The line of CW2 names the path, the step key and the error of the system.
- CY9. The documentation at the head of the crate (`lib.rs`) no longer says that a log has no size cap. It names `DEFAULT_LOG_CAP` and `StepStart::log_cap`, says that past the cap the head and the tail are kept and the middle is dropped with the note of `pero_contracts::step_log`, and that a log that the wrapper gave up is named by `log_stop` of the step result.

## 6. Examples

`entry(i, n)` is a line of output of exactly `n` bytes with its line feed, written at T0 + i milliseconds: the bytes of `encode_line(T0 + i ms, stream, false, text)` with a text of `n − 30` bytes. The files below are described by their parts; every part ends with a line feed.

**X1, two drops.** `LogFile::with_cap(path, 65_536)`: `C` = 65 536, `Q` = 16 384, `T` = 49 152. The entries are `entry(0, 1000)`, `entry(1, 1000)`, … one by one.

- After `entry(64, 1000)` the file is the header and 65 entries: 65 011 bytes. Entry i begins at the offset `11 + 1000·i`.
- `entry(65, 1000)` does not fit: 66 011 is more than 65 536. The head is the entries 0 to 15: 16 000 bytes, and one more would pass `Q`. The first entry that begins at 49 152 or later is entry 50, at 50 011. So the entries 16 to 49 are dropped, 34 entries of 34 000 bytes, and the tail is the entries 50 to 64. The new file is:

  | Part | Bytes |
  | --- | --- |
  | `pero-log 1 gap=16000` | 21 |
  | the entries 0 to 15 | 16 000 |
  | `2026-12-25T03:00:00.065Z gap bytes=34000 lines=34` | 50 |
  | the entries 50 to 64 | 15 000 |
  | the entry 65 | 1 000 |

  32 071 bytes. Read as 015, section 5.9, says: entry 15 has the position 15 000, the note has the position 16 000, entry 50 has the position 50 000, and the end of the log is 66 000.
- The entries 66 to 98 are appended: 65 071 bytes. In this file entry 50 begins at 16 071 and entry `50 + j` at `16 071 + 1000·j`.
- `entry(99, 1000)` does not fit. The first entry that begins at 49 152 or later is entry 84, at 50 071. The entries 50 to 83 are dropped as well. The new file is `pero-log 1 gap=16000`, the entries 0 to 15, `2026-12-25T03:00:00.099Z gap bytes=68000 lines=68`, the entries 84 to 98, and the entry 99: again 32 071 bytes. The end of the log is 100 000.

**X2, no head and no tail.** `LogFile::with_cap(path, 65_536)` and entries of 16 414 bytes, the longest that 015 allows. After three of them the file has 49 253 bytes; they begin at 11, 16 425 and 32 839. The fourth does not fit. The first entry alone is larger than `Q`, so the head is empty, and no entry begins at 49 152 or later, so the tail is empty. The new file is `pero-log 1 gap=0` (17 bytes), `2026-12-25T03:00:00.003Z gap bytes=49242 lines=3` (49 bytes) and the fourth entry: 16 480 bytes. The note has the position 0 and the fourth entry the position 49 242.

**X3, the default cap.** `LogFile::create(path)` and entries of 16 414 bytes. The file grows to 3 194 entries, 52 426 327 bytes. The next entry, number 3 194 counted from 0, causes the first drop: the head is 798 entries of 13 098 372 bytes, the note counts 1 598 entries of 26 229 572 bytes, the tail is the 798 entries from number 2 396 on, and the file is 26 213 237 bytes with the new entry. Its header is `pero-log 1 gap=13098372`.

**X4, a log that was given up, and its result.** A step with the cap 65 536 whose command writes 1 000 lines of 84 to 86 bytes as entries. A folder stands at the temporary name when the first drop is due, so the temporary file cannot be created. The wrapper writes one line to the log of the daemon, of this kind:

```text
cannot drop the middle of the log file /data/…/attempt-1.log: Is a directory (os error 21); the log of the step s is given up, and its command goes on
```

The log file stays as it was: the header and the first 767 entries, 65 533 bytes, without a note. The command runs to its end, and the result is, as `serde_json::to_string` writes it:

```json
{"format":1,"run_id":"2026-12-25T03-00-00Z_0007","step":"s","attempt":1,"started_at":"2026-12-25T03:00:00.000Z","ended_at":"2026-12-25T03:00:04.000Z","exit":{"kind":"exited","code":0},"log_stop":"write_failed"}
```

The run id of the example is only a shape; a test compares the members, not this text. Without the folder the same step ends with the same `exit` and times and without the member, and its log is the header `pero-log 1 gap=16316`, a head of 191 entries, a note for 385 entries of 32 890 bytes, and the tail.

## 7. What changes in 121

### 7.1 Amendments of the specification of 121

The developer makes these changes and no other in `tasks/121-wrapper-logs/spec.md`. A code block holds exact text: a whole list item, which is one line of the file, or, where the words above the block say so, one sentence of such a line. “Old” is the text at main b48bcf7, and every old text stands exactly once in the file (checked by a script of this design, `notes.md`). Typographic quotation marks and apostrophes are part of the texts.

**From when.** The new text holds from the merge of 123. Until then the old text holds. Nothing is built on either in between: 300-assembly waits for 123, and the engine that reads the member waits for 024.

Why these five: the member of 019 makes J5 untrue and one clause of J4 inexact, and 019 found that D15, LIM13 and A13 name the wrong end of the gap: a client of the API cannot see the member until 024-contracts-attempt-log-stop is merged and the engine copies it (019, section 13 and assumption A4). The board names J5, D15, LIM13 and A13; J4 is added here because its last clause says that the result file is what it would have been without the failure.

**(a) The pointer paragraph.** A new paragraph directly under the line that begins `Design iteration 2.` (line 3), with an empty line before and after it:

```text
Task 123-wrapper-log-cap changed statements of this specification when it added the size cap of a log and set the member `log_stop` of the step result. Changed: the last sentence but one of D15; J4; J5; LIM13; A13. The old and the new text of each stand in section 7.1 of `tasks/123-wrapper-log-cap/spec.md`. This file holds the new text, and it holds from the merge of 123. Every statement here that is marked **Interim (123)** ends with that merge, and section 7.2 of that specification lists what else of this file the cap touches.
```

**(b) D15** (line 55). One sentence changes; the rest of the item stays as it is. Old, the sentence:

```text
Until both are merged the gap stays.
```

New, in its place:

```text
With both merged, the result file says it and the daemon reads it; for a client of the API the gap stays until 024-contracts-attempt-log-stop is merged and the engine copies the member into the step state (019, section 3 and assumption A4). (Text of 123: this sentence. It read “Until both are merged the gap stays.”)
```

**(c) J4** (line 370). Old:

```text
- J4. After J3 the wrapper goes on reading both pipes exactly as before, up to the end of the capture (H1, H3), and drops the bytes. The command is not signalled, is not slowed down more than by an ordinary reader, and its `exit`, `stop`, `started_at`, `ended_at` and the result file are what they would have been without the failure.
```

New:

```text
- J4. After J3 the wrapper goes on reading both pipes exactly as before, up to the end of the capture (H1, H3), and drops the bytes. The command is not signalled, is not slowed down more than by an ordinary reader, and its `exit`, `stop`, `started_at` and `ended_at` are what they would have been without the failure. The result file is written as without it and differs by one member, `log_stop` (J5). (Text of 123: the last sentence, and the result file taken out of the one before it.)
```

**(d) J5** (line 371). Old:

```text
- J5. No failure of the log makes `run_wrapper` return an error, and none is written into the step result other than by J1.
```

New:

```text
- J5. No failure of the log makes `run_wrapper` return an error. A failure of the log is written into the step result in two ways and in no other: a log that could not be created, by J1; and a log that the wrapper gave up (J3), by the member `log_stop` with the value `write_failed` (019, M1 to M5; 123, section 5.6). (Text of 123: the second sentence. The statement ended “and none is written into the step result other than by J1.”)
```

**(e) LIM13** (line 635). Old:

```text
- LIM13. A log whose writing failed ends where the failure left it, and only the daemon’s log says why (J3, D15). A client of the API cannot tell such a log from a complete one until 019 and 123 are merged (section 11).
```

New:

```text
- LIM13. A log whose writing failed ends where the failure left it. The daemon’s log says why (J3), and the step result names such a log with `log_stop` (J5). A client of the API cannot tell it from a complete one until 024-contracts-attempt-log-stop is merged and the engine copies the member into the step state (019, section 3 and assumption A4; D15). (Text of 123: the step result in the second sentence, and the end of the third, which read “until 019 and 123 are merged (section 11)”.)
```

**(f) A13** (line 657). Old:

```text
- A13. In this task the step result says nothing about the log, so a client cannot tell a log that stops in the middle from a complete one; 019-contracts-step-log-state adds the member and 123 sets it (D15, section 11). **For the person.**
```

New:

```text
- A13. In this task the step result says nothing about the log, so a client cannot tell a log that stops in the middle from a complete one; 019-contracts-step-log-state adds the member and 123 sets it (D15, section 11). From the merge of 123 the result file says it; a client of the API can tell only once 024-contracts-attempt-log-stop is merged and the engine copies the member (019, assumption A4). **For the person.** (Text of 123: the second sentence.)
```

`tasks/121-wrapper-logs/test-cases.md` is not edited: none of its cases asserts one of the five (019, section 9.3, point 7), and its table of statements stays right.

### 7.2 Other texts of 121, 019, 015, 112 and 021 that this task touches

These are not edited. A text marked **Interim (123)** says itself that it ends here; the others are extended by statements of this specification, and three are replaced in their letter: the sentence of 121 G1 on the file that the value appends to, 121 Y5, and the list of 121, section 3, with O8. The table says for each what holds now.

| Text | With this task |
| --- | --- |
| 121, the head paragraph “Interim”, LIM1 and A14 | The interim ends: a log has a cap (CF6). A14 is decided as it proposed (CD1, CD4) |
| 121 D16 and section 11.1 | Decided here. Two things differ from the proposal: `LogFileError` gains a variant (CD15), and a cap has bounds (CD2) |
| 121 G1 to G3 | Hold for `with_cap` too (CF1). “The value it returns appends to that very file” holds until the first drop; then it appends to the file that took the name (CR1) |
| 121 G4 | Holds for an entry that fits (CF3). CE1 adds what `append` refuses, and CF4 what it does for an entry that does not fit |
| 121 G5 | Its first sentence holds for every file: no byte of a file is changed or removed, and a file is never made shorter (CV2, CV3, CY3). Its interim ends: there is a second rename, and a header can name a note |
| 121 G9 | Holds with “whole entries” read as 015 does: lines and at most one note (CV1). Before a rename of CR1 the name leads to the replaced file |
| 121 G10 | Holds for a drop too (CR4) |
| 121 J3 | Unchanged in its words. `LogFile::append` can now also fail in a replacement (CW2), and “as the failed write left it” is CS6 |
| 121 O4, O6 | Unchanged (CW1) |
| 121 O7 and LIM8 | The handling of a read includes the drops that its entries cause (CW4, CL2) |
| 121 O8 and section 3, the list of what the wrapper holds | One more block of at most 65 536 bytes while a drop copies (CW6) |
| 121 H5 | Holds (CW5) |
| 121, section 4.7 | Holds (4.5): the result file is a `StepResult`, now with the member of 019 when the log was given up |
| 121 Y1, Y3, Y6, Y7 | Hold (CY1, CY2, CY6) |
| 121 Y5 | `LogFile` also uses `std::os::unix::fs::FileExt`; still no Tokio and no clock (CY2) |
| 121 XL2 | Widened by one more command for a tree with unfinished code (XC3) |
| 121 XL6 | Held: no acceptance case of 121 writes more than 1 MiB into a log, so all of them pass under the default cap (9.4) |
| 121, section 10, the notes for 112, 230 and 300 | Section 11 of this file |
| 121 test cases, check 115 | It was the check of the code of 121 (“no second rename”, “`LogFileError::Append` is produced by no test”). The cases of kind R of this task check the file as it is now |
| 019 M1 | 123 adds the failure of the replacement, as M1 allows (CS1) |
| 019 M2 | After a failed replacement the log is a whole version, without the beginning of an entry (CS6) |
| 019 M6 | The interim ends: the wrapper sets the member (CS2) |
| 015, design review 2, finding 2 | The three tests that it asks of the writer for F7.4 are cases 9, 10 and 11 |
| 112 SC2 and N13 | Kept: the file of a log has at most `MAX_LOG_CAP` bytes, its header and its note included, so no read of a log of this writer is cut by the bound of the store (CV8) |
| 112 FI3 and FI6 | The unfinished new file has the temporary name, which the store never looks at (CV7), and the note is at its place in every version that has the name of the log (CV8) |
| 021, the reworded B15 of 013 and the comments of `next` and `more`: a read with `after` that the bound of the store cut | It does not arise for a log of this writer (CV8). A position that an answer gave as `next` stays a position to read on from after every drop (CV4), and the end of the log never moves back (CF12), so `next` is never below `after` |

### 7.3 Code

- `crates/pero-wrapper/src/logfile.rs`: the cap, the counts, the replacement, `with_cap`, `cap`, the variant `Replace`, the three constants. The handle is opened for reading and writing.
- `crates/pero-wrapper/src/document.rs`: the member `log_cap` and `StepStart::log_cap`.
- `crates/pero-wrapper/src/capture.rs`: the capture reports whether the log was given up; the one place that takes a `LogFileError` apart for its log line gains the variant.
- `crates/pero-wrapper/src/command.rs`: `LogFile::with_cap` with the cap of the document; the function that builds the result takes whether the log was given up, and the literal `log_stop: None` at its line 215 becomes that value; the place that takes a `LogFileError` apart gains the variant.
- `crates/pero-wrapper/src/lib.rs`: the exports of the constants and the sentences of CY9.
- Not changed: the files of CY1.

## 8. Process safety

Section 6 of the 120 specification (X1 to X11), section 7 of the 121 specification (XL1 to XL11) and section 6 of the 122 specification (XG1 to XG11) bind every session of this task as they stand: the acceptance test author, the developer, the code reviewer, the integration tester, and anyone who experiments with the code. A breach is a P0 finding. What this task adds or restates:

- XC1. **This task signals nothing and touches nothing that signals** (CY1). No test of this task sends a signal, calls `pero_platform::send_signal`, or runs `kill`, `pkill` or `killall`, and no command of a test step contains them. No test of this task sets a timeout, makes a stop request or calls `Stopper::request_stop` or `request_stop`: no case asks the product for a signal at all. The rule holds by its letter: a step that a test only builds and never starts is given no timeout either (case 22).
- XC2. **Tests without a process.** The tests of `LogFile` and of `StepStart::log_cap` start no process and hold no sender. The acceptance tests among them are a target of their own, `wrapper_log_cap_pure`, which never names `Launcher`, `launcher`, `Sandbox::start_daemon` or `pero_exe`.
- XC3. **Unfinished code** (120 X7 with the widenings of 121 XL2 and 122 XG6). On a tree with a mutant, a changed condition or code that its developer has not finished, exactly these three commands may be run:

  ```
  cargo test -p pero-wrapper --lib -- --skip real::
  cargo test -p pero-acceptance --test wrapper_logs_pure
  cargo test -p pero-acceptance --test wrapper_log_cap_pure
  ```

  The third is the widening of this task, for the reason of 121 XL2: the target starts nothing and builds no `pero` binary, so nothing of the tree runs in it but `LogFile` and the builder, and neither can reach a sender. Everything else waits until the three are green: `real::`, the target `wrapper_log_cap`, every other acceptance target, `cargo test --workspace` and `scripts/check.sh`. The developer of this task changes `capture.rs` and `command.rs`, which stand next to the stop sequence, so this order holds for the whole of the development. A `LogFile` that is wrong is therefore found in a test without a process before any wrapper runs it.
- XC4. **Everything a test starts ends by itself within 30 seconds, whatever the wrapper does** (120 X5, 121 XL3). The two commands of this task, BIG and GIVEUP, wait at gates that share one budget of 200 rounds of a tenth of a second: 24 seconds as measured here for GIVEUP under `/bin/sh`, 23 in 121 for BIG. Neither leaves a process behind: each `sleep` is run in the foreground of its shell.
- XC5. **No write into a pipe that nobody reads can block** (121 XL3). No command writes more to one stream than an empty pipe takes, 65 536 bytes, unless the test has seen everything written before in the log. A log that drops its middle no longer shows every line, so the tests of this task see a round by the **end of the log**, the position behind its last whole entry, which no drop moves back (CF12) and which reaches the sum of a round only when the wrapper has read all of it. For a log that was given up nothing more can be seen: GIVEUP writes at most 11 290 bytes to each stream after the last moment at which the test has seen all earlier output in the log (`test-cases.md`).
- XC6. **No wrapper of this task waits on the clock.** A wrapper waits with the clock for a deadline, for the end of a grace, for the poll of 122 and for the bound of 121 H3. No case of this task sets a timeout or stops a step, and no command leaves a process on a pipe, so none of the four waits arises: every wrapper ends when its command has ended, on a clock that stands and also when its test has failed and the clock file is gone. So no case needs the function of 122 TR2, and a wrapper that is left after a test of this task hangs for a fault of its own (120 K-L13).
- XC7. **Leftovers** (120 X9, 121 XL7, 122 XG8). After the tests, and after the 30 seconds of XC4, the session looks with `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl pero_wrapper-`, `pgrep -fl wrapper_log_cap` and, for every other wrapper target it ran, `pgrep -fl wrapper_logs-`, `pgrep -fl wrapper_run-` and `pgrep -fl wrapper_grace_group-`; and for every wrapper that the first look finds with `pgrep -P <id of that wrapper>`. A process that is left is a finding: its id and its command line are written to `notes.md` or to the integration report, it is not signalled, and no run is repeated before the cause is found.
- XC8. **A session never interrupts a running test binary** of a wrapper target (122 XG7): a time limit around a test command is ten minutes at least, long enough for every watchdog to end the tests by itself. **Output of test runs goes to files** (121 XL8).
- XC9. **No real secret** (121 XL9), and **prototypes are pure** (121 XL10): a prototype of the file is a function over files under `target/`; it starts no `pero wrapper` and sends no signal.
- XC10. **Files of a test.** A test of this task works in a temporary folder of its own or in its sandbox. Case 20 writes about 52 MiB into its temporary folder and needs about 80 MiB there for a moment; every other case keeps less than 2 MiB in its folder at any moment.

## 9. How it is tested

### 9.1 Without a process

Almost every statement is about `LogFile` and is tested without a process, through `with_cap` with a small cap, in a temporary folder: the target `tests/acceptance/tests/wrapper_log_cap_pure/`. Such a test computes what it expects with code of its own, the **reference**, written from CF2 to CF4 in the plainest way: it keeps every entry in a list and builds the whole file anew for every entry. It also reads every version as 015, section 5.9, says, with a copy of that procedure in its own support, and checks positions against sums that it keeps itself; so a fault of the reference and a fault of the product cannot hide each other. Generated inputs come from the generator of 121 (xorshift on 64 bits, a named seed, draws in a fixed order). The sizes are drawn so that entries of the smallest and of the largest size, and runs of small ones, all occur around the borders of the head and of the tail.

One case runs at the real default cap (case 20), because that is the number every installation runs with.

### 9.2 A failure that a test can provoke

A full disk cannot be staged in a test on both systems. A replacement can be made to fail without it, and for every user, root included:

- **A folder at the temporary name.** After the log was created, the test creates a folder with the temporary name. The drop then fails at step 2 of CR1: the system refuses to open a folder for writing, on both systems with the kind `IsADirectory`. This is the failure of the cases with a real wrapper, because it needs nothing but a folder in the attempt folder, and the result file can still be written beside it: it is the test that 019 asks for, a failed append together with a result that is written.
- **A folder at the name of the log.** The test moves the log file to another name and puts a folder at its place; the `LogFile` goes on writing to its file through its handle. The drop then fails at step 4 of CR1, the rename, after the new file was written, and the test sees that the temporary file is removed.

A write at the end of the file that fails (CE4) is still provoked by no test of any kind, as in 121: it is read (case 50), and the path behind it, from a failed `append` to the member of the result, is the same for every variant and is run by cases 31 and 44.

### 9.3 Time

No test waits for time to pass, and the cap reads no clock (CR5). In the tests with a real wrapper the clock file of the sandbox stands between the moves of the test, so the time of every entry, and with it the time of every note (CD11), is one the test set: the test moves the clock only while the command waits at a gate and all earlier output is in the log. No wrapper of these tests waits on the clock (XC6).

### 9.4 The frozen tests of 120, 121, 122, 112 and 019: none changes

**This task changes no line of a frozen test and no line of the harness.** Checked by reading every use of `LogFile`, `LogFileError` and `StepResult` under `tests/acceptance/` at main b48bcf7:

- `wrapper_logs_pure/file.rs` (cases 36 to 44 of 121) calls `LogFile::create` and `append` with whole entries of 015, writes less than 300 bytes into a log, and matches on the error with an arm for every other variant (`other => panic!`) or with `matches!`; a third variant compiles.
- `wrapper_logs/**` (cases 51 to 74 and 134 of 121) never calls `log_cap`; its largest log is 274 651 bytes, far below the default cap, so no header gains `gap=` and its reader, which asks for a header of 11 bytes, holds. No case reads `log_stop` or compares the text of a result file.
- `wrapper_run/**` (120) and `wrapper_grace_group/**` (122) build steps without a cap; their logs, where they have one, hold a few lines.
- `state_logs/search.rs`, case 51 of 112, creates a log with `LogFile::create` and appends two lines of the encoder.
- `contracts_step_log_state/**` (019) tests the type, not the wrapper.

The new tests are new files only: the two targets `tests/acceptance/tests/wrapper_log_cap_pure/**` and `tests/acceptance/tests/wrapper_log_cap/**`, each with its own `main.rs` and its own `support.rs`; they include nothing of another target. `tests/acceptance/Cargo.toml` needs no change: `pero-wrapper`, `pero-contracts`, `pero-platform`, `pero-state`, `tempfile` and Tokio are there.

### 9.5 Both systems

`scripts/check.sh` runs on macOS locally and on Linux in the pull request check. No case can run on one system only. The commands of the test steps use what the frozen BIG of 121 uses. GIVEUP was run under `/bin/sh` and `/bin/dash` of macOS (`notes.md`).

## 10. Files, dependencies and size

The task owns the crate `pero-wrapper` and may touch:

- `crates/pero-wrapper/src/logfile.rs`, `document.rs`, `capture.rs`, `command.rs` and `lib.rs`, within section 7.3, and `crates/pero-wrapper/src/tests/**`. The unit tests of 120, 121 and 122 stay, as they are or adapted to a private function that changed its signature; none is removed.
- `tasks/121-wrapper-logs/spec.md`, for the amendments of section 7.1 and nothing else.
- `tasks/123-wrapper-log-cap/**`, and the section `## 123-wrapper-log-cap` of `docs/open-questions.md`.
- The acceptance test author only: the two new folders of 9.4.

It does not touch the files of CY1, `crates/pero-wrapper/Cargo.toml`, any other crate, the contracts, the platform crate, the harness under `tests/acceptance/src/`, any existing test target, any manifest or `Cargo.lock`. The engine stub in `crates/pero/src/engine.rs` needs no change: it names no log.

Dependencies: none is added and no feature is turned on. The crate has `pero-contracts` (the header, the note, `LogEntry::decode`), `log` and `thiserror`; the acceptance crate has everything the new targets use.

Size: about 300 changed lines of product code, most of them in `logfile.rs`; about 350 lines of unit tests; 3 163 lines of acceptance tests in the 14 files of the two targets, as they were written at bb90e50, of which 1 465 are the two `support.rs` (design 1 estimated about 1 000). The task stays one pull request (CD18): what grew against the estimate is the frozen tests and not the code; the part to read with most care is the replacement and its counts.

**Split: none.**

## 11. Notes for other tasks

The main session passes these on. No task in another crate is needed, and this task waits for none.

- **112-state-logs.** Nothing changes. N13 is kept: the file of a log has at most `MAX_LOG_CAP` bytes, which is `LOG_SCAN_LIMIT` (CV8), and the note is at its place in every version that has the name. From this task on a log is replaced as a whole when its middle is dropped (015 F7.4), which the store already allows for by reading through one handle per call.
- **113-state-prune and 230-ops-prune.** A wrapper that is killed during a drop leaves a file with the temporary log name of up to half the cap and 119 bytes beside its log (CV6). It goes with its run folder (113 D9).
- **151, 152, 153, 158 and 161, reading and following a log.** A log of more than the cap shows its beginning, one note and its end. A follower that is more than about a quarter of the cap behind the end can find its place dropped: it then gets the note, with the bytes and the lines that are missing, and goes on behind it; the note can come again later with larger numbers (CV4, CV5). Show it in words such as “385 lines (32 890 bytes) were dropped here: the log passed its size cap”. The time of the note is the time of the latest drop, so it is later than the lines that follow it. An entry with `+` directly behind the note continues an entry that was dropped: it is shown on its own and never joined to the entry in front of the note (CL7).
- **200 to 203, run engine.** Do not call `StepStart::log_cap` in the first version; without it the cap is 50 MiB. One running attempt takes at most 50 MiB of disk for its log, and 75 MiB for a moment during a drop (CC3). Read `log_stop` as 019 says; with this task it is set (CS2). A test with a clock that stands needs nothing new: the cap never waits.
- **212, recovery.** A wrapper that was killed leaves a log that is a whole version, whatever it was doing (CV6), and no result.
- **300-assembly and 301.** With this task the interim of 121 is over: no assembled Pero has a log without a cap, and none has the interim of 019 M6. Worth one failure test in 301: a step that writes more than the cap, read through the API from the start, from the end and by following, so that the reader of 112, the answer of 151 and this writer are run together once; no test of this task goes through the store.
- **If the cap is to become a setting** (for the person, CA1): it is a new row of the settings table of 130 with the range `MIN_LOG_CAP` to `MAX_LOG_CAP`, a task of `pero-config`, and one call of `StepStart::log_cap` in the engine. Nothing of this crate changes. Above 64 MiB it also needs the bound of 112 to move (112 A1).
- **The documentation of workflows.** Of an output of more than 50 MiB per attempt the log keeps about the first 12.5 MiB and the last 12.5 to 37.5 MiB, with a line that says how much is missing. A step that produces more output than that for a purpose writes it to a file of its own.
- **The next task whose acceptance test author changes the harness.** The two comments that 120 passed on (120, section 10.1, the last point) are still out of date; this task does not touch the harness.

**A possible task, only if the person wants it:** `137-config-log-cap` (crate `pero-config`, then a line in 200): the setting of the note above. Not needed for the first version.

## 12. Known limits

- CL1. The middle of a log that passed its cap is gone. Nothing keeps it, and no setting of the first version makes the cap larger.
- CL2. **A drop holds the wrapper’s thread** for the time of its copy: milliseconds for the default cap on a local disk whose cache holds the file, more on a slow or busy disk. While it runs the wrapper reads no pipe and looks at no stop request, so a termination signal, a kill or the end of a grace is late by that long (121 LIM8, CW4).
- CL3. **A drop needs room.** While it runs, up to half the cap and 119 bytes more are on disk (CC3). On a disk that cannot take them the drop fails and the log is given up (CD13): it then holds the beginning of the output up to the cap and nothing of the end, and the result says `write_failed`. A person who looks for the last words of a failed step finds them missing exactly when the disk was full.
- CL4. A wrapper that is killed during a drop leaves the temporary file behind (CV6).
- CL5. A long line of output is several entries, and a drop can take some of them and leave others (CD5). The kept parts carry their `+`.
- CL6. Nothing is flushed (CD16). After a crash of the machine during or shortly after a drop, the name of the log can lead to a file whose bytes never reached the disk: short, empty, or with a header that names a note which is not there. The reader of 112 answers such a file with an error of the call (112 FI6); 121 LIM9 says the same of every log.
- CL7. A value that a command writes in two pieces with other output between them is not masked in any log (121 LIM4). After a drop the two pieces can be the last entry of the head and the first of the tail; the note stands between them.
- CL8. A follower that falls further behind than the tail loses lines to a drop and is told so by the note (CV5).
- CL9. Ended by 124-wrapper-links. The temporary name is never opened when something has it: a symbolic link, a file with another name or a named pipe that somebody put at that name in the attempt folder is removed as a name, and the new file is one that the call creates itself (124, NF1 to NF5). What stays a limit is in section 12 of that specification: the folders above the name, and a process that gives a name to something else after the wrapper has created its file. (Text of 124: the whole item.)
- CL10. A wrapper from before this task does not read a document with `log_cap` (`deny_unknown_fields`) and writes no result for it. The member is written only when `StepStart::log_cap` was called, which the first version never does, so no pair of builds of 019, section 7, meets it.
- CL11. The data root is on a file system on which a rename replaces a file in one step and an open handle keeps the replaced file, as every state file of Pero assumes.
- CL12. The limits of 120, 121 and 122 hold as they are, LIM16 of 121 among them: a machine that gives pipes of less than 65 536 bytes.

## 13. Assumptions

Recorded in `docs/open-questions.md` under `## 123-wrapper-log-cap`. None of them has to be answered before development. Three carry a question for the person: CA1, CA3 and CA5.

- CA1. **For the person.** The cap is 52 428 800 bytes, counts every byte of the file, and is a constant: no setting in the first version (CD1, CD3; 130 D21). `StepStart::log_cap` is where a setting would enter.
- CA2. A cap is at least 64 KiB and at most 64 MiB, and a value outside is taken as the nearest bound, not refused (CD2).
- CA3. **For the person.** The head is the first quarter of the cap and is fixed at the first drop; a drop keeps what stands in the last quarter of the cap, so a capped log holds between a quarter and three quarters of the cap of its newest output (CD4; 121 A14).
- CA4. The time of the note is the time of the entry that made the drop necessary (CD11).
- CA5. **For the person.** A drop that fails gives the log up: the log keeps its beginning up to the cap, the step goes on, and the result says `write_failed` (CD13; with 121 A11).
- CA6. Nothing is flushed to disk (CD16; 121 A12).
- CA7. The cut falls on entries; a long line can lose some of its parts (CD5).
- CA8. The wrapper writes no line to the daemon’s log for a drop (CD17).
- CA9. `LogFile::append` refuses bytes that do not end with a line feed, an entry longer than 015 allows, and an entry that causes a drop and is no line of output; it checks nothing else (CD12).
- CA10. After any error a `LogFile` writes nothing more (CE6).
- CA11. A failed replacement is a new variant of `LogFileError`, not a use of `Append` (CD15).
- CA12. `log_stop` is set for every failed call of `append`, also for the one that the encoder rules out (CD14).
- CA13. One acceptance case writes 52 MiB into a temporary folder, to test the default cap at its real size (9.1).
- CA14. J4 of 121 is reworded besides the four statements that the board line names (7.1).
- CA15. A drop runs in place, in the one future of the wrapper, and is not given to a blocking thread: a reading of “work that blocks for long” in `CLAUDE.md`, “Async runtime” (CD10, limit CL2). Measured with the file in the cache: 6 to 9 milliseconds for a drop on macOS by the design, 8 to 13 on Linux by design review 1. Not measured: a cold cache, a slow disk (CU2).

## 14. Unverified

The design was tried with a throwaway program on macOS (`target/design1-123/`, not committed; `notes.md` says what it did and what it showed): the model of 5.2 as a reference over lists, a writer that works by numbers and positioned reads as CR1 to CR3 say, both compared byte for byte for generated entries, and the time of a drop at the default cap. No code of the product was written or run. Not verified:

- CU1. **Linux: the two provoked failures are settled by design review 1** (its point 7). The design used no Linux machine and took from `open(2)` and `rename(2)` that opening a folder for writing and renaming a file onto a folder fail with `EISDIR` there. The review ran both in a Linux container, on overlayfs and on tmpfs: both fail with `EISDIR`, the folder at the temporary name stays empty, and a handle that was opened before a rename over its name keeps the replaced file. Cases 13 and 14 assert the kind `IsADirectory`; case 31 asserts no kind and needs only that the drop fails. Still not run on Linux: any Rust code of this task.
- CU2. **The time of a drop on other disks.** 6 to 9 milliseconds were measured on one machine with a local solid state disk and the file in the cache. Nothing was measured on a slow disk or under memory pressure.
- CU3. **The cost of case 20 in a debug build.** The prototype wrote 200 MiB through a 50 MiB cap in 0.15 to 4 seconds in Python; the Rust test was not written.
- CU4. **The numbers of X4 and of cases 30 to 32** come from a model of sizes, not from a wrapper: 767 entries and 65 533 bytes for the log that was given up, seven drops for BIG. The tests compute them from the reference and do not take them from this text.
