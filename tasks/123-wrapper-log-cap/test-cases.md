# 123-wrapper-log-cap: test cases

Design iteration 2: case 22 no longer sets a timeout; the commands of cases 59, 65 and 66 are corrected; the review cases 52 and 55, the first safety rule, the convention “Generated” and the explanation of case 10 are made exact (`notes.md`, “Design 2”). No other case changed. The statements are those of `spec.md`: section 5 (CK, CF, CR, CE, CW, CS, CV, CC, CY) and section 8 (XC). “121 G4” is a statement of the 121 specification, “015 F7.4” one of the 015 specification, “019 M4” one of the 019 specification.

**Read section 8 of `spec.md`, and section 6 of the 120 specification, before you run anything.** No test sends a signal, and on a tree with unfinished code only the three commands of XC3 may be run.

Kinds:

- **A**: acceptance test, written by the acceptance test author from this file and frozen before development. Cases 1 to 22 are the new target `tests/acceptance/tests/wrapper_log_cap_pure/` and start no process. Cases 30 to 36 are the new target `tests/acceptance/tests/wrapper_log_cap/` and start a real `pero wrapper` through the launcher of the harness.
- **U**: unit test, written by the developer in `crates/pero-wrapper/src/tests/`.
- **R**: checked by the code reviewer by reading.
- **C**: a command that the developer runs, in the order given, and that the code reviewer may repeat.
- **I**: run by the integration tester.

The numbers 23 to 29, 37 to 39 and 49 are not used.

## Safety rules for every test

Section 6 of the 120 specification, section 7 of the 121 specification, section 6 of the 122 specification and section 8 of this one bind every case here. In short:

- No test calls `pero_platform::send_signal`, and no test and no test command runs `kill`, `pkill` or `killall`. No case sets a timeout, also not on a step that it only builds and never starts, makes a stop request or calls a `Stopper`: no case asks the product for a signal (XC1).
- Cases 1 to 22 start no process at all and name neither `Launcher`, `launcher`, `Sandbox::start_daemon` nor `pero_exe` (XC2). They and the unit tests outside `real` are the only tests that may be run on a tree with unfinished code (XC3).
- The two commands below end by themselves within 30 seconds, also when the test fails or the product does nothing, and leave no process behind (XC4). Neither writes more to one stream than an empty pipe takes without a reader, 65 536 bytes, unless the test has seen everything written before in the log (XC5); the table of the commands says how much each one writes.
- A real wrapper is started only through `pero_acceptance::launcher` and awaited only through `wait_for` and `pero_acceptance::wait_wrapper` (120 X10).
- No wrapper of a case waits on the clock (XC6), so a case that fails leaves a wrapper that ends with its command.
- Every value to mask is plainly made up (XC9).
- The output of a test run goes to a file, a session never interrupts a running test binary of a wrapper target, and after a run the session looks for leftovers as case 64 says (XC7, XC8).

## Conventions of cases 1 to 22

- T0 is the `Timestamp` `2026-12-25T03:00:00.000Z`. “T0 + i ms” is `Timestamp::from_unix_millis(T0.as_unix_millis() + i)`.
- `dir` is a temporary folder (`tempfile::tempdir()`), `path` is `dir/attempt-1.log` and `tmp` is `dir/.attempt-1.log.tmp`. “`dir` holds only the log” means that the names in `dir` are exactly `attempt-1.log`.
- `HEADER` is the 11 bytes `pero-log 1` + line feed. `SMALL` is 65 536, which is `MIN_LOG_CAP`; with it `Q` is 16 384 and `C − Q` is 49 152.
- **`entry(i, n)`** is a line of output of exactly `n` bytes with its line feed, for `n` from 30 to 16 414: what `pero_contracts::step_log::encode_line` appends for the time T0 + i ms, the stream `Out` when i is even and `Err` when it is odd, `continued` false, and a text of `n − 30` bytes, all of them the lower-case letter with the number `i mod 26` (`a` for 0).
- **`note(i, bytes, lines)`** is what `LogEntry::Gap(LogGap { at: T0 + i ms, bytes, lines }).encode` appends, and **`header(g)`** what `LogHeader { gap_at: Some(LogPosition::new(g)) }.encode` appends.
- **The reference** is code of the test, written from CF2 to CF4 in the plainest way. It keeps the cap, every entry that was appended, in a list, and, once a drop was made, the number of entries of the head, the number of the first entry of the tail, and the time of the note. For an entry it first decides by the length of the file whether CF3 or CF4 applies, and for CF4 it walks over the entries that the file holds, with their offsets in that file. The bytes of the file are built from the list whenever the test compares. It does not look at the product.
- **`read_after(file, after)`** is the procedure of section 5.9 of the 015 specification, as code of the test: it returns the header, the entries with their positions, and the position to continue from.
- **“The version is right”**, for the list `all` of every entry appended so far: the bytes of the file at `path`, read anew, (a) equal the bytes of the reference; (b) are at most as many as the cap; and (c) `dir` holds only the log.
- **“The version reads right”**, for the same list: `read_after(file, LogPosition::START)` returns lines that are entries of `all`, in the order of `all`, each with the position that is the sum of the lengths of the entries before it in `all`, and each equal to that entry byte for byte when it is encoded again. When the header names no note, every entry of `all` is returned. When it names one at `g`: `g` is at most `Q`; exactly one `LogEntry::Gap` is returned, with the position `g`; the entries of `all` that are not returned are one run of neighbours whose first has the position `g`; their number and the sum of their lengths are `lines` and `bytes` of the note. The position to continue from is the sum of all lengths.
- **Generated** entries come from xorshift on 64 bits with the three shifts of the generator of 121 (`x ^= x << 13; x ^= x >> 7; x ^= x << 17`) and nothing else of that generator: it is started with the seed that the case names, its draws are taken in a fixed order, and “the next draw modulo m” is the whole draw modulo m. Entry i is `entry(i, n)` with `n` drawn so: `d` is the next draw modulo 100; for `d` below 60, `n` is 30 plus the next draw modulo 200; for `d` below 90, 30 plus the next draw modulo 4 000; for `d` below 97, 16 414 minus the next draw modulo 40; otherwise `n` is 30 and no second number is drawn.
- “Read through a handle” means: all the bytes that the handle gives from its start.

## Acceptance tests without a process: the constants and the creation

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | — | Read the constants | `DEFAULT_LOG_CAP == 52_428_800`, `MIN_LOG_CAP == 65_536`, `MAX_LOG_CAP == 67_108_864`, and `MAX_LOG_CAP <= pero_state::LOG_SCAN_LIMIT` | CK1, CV8, 112 N13 | A |
| 2 | `dir` is empty | `LogFile::with_cap(path, 100_000)`; a second log in a folder of its own with `LogFile::create` | Both `Ok`. Each file holds exactly `HEADER`, and its folder holds only the log. `cap()` is 100 000 for the first and 52 428 800 for the second | CF1, CF2 | A |
| 3 | Five folders | `LogFile::with_cap` with the caps 0, 65 535, 65 536, 67 108 865 and `u64::MAX` | All `Ok`, each file is `HEADER`. `cap()` is 65 536, 65 536, 65 536, 67 108 864 and 67 108 864 | CF1 | A |
| 4 | `path2` is `dir/missing/attempt-1.log`; the folder `missing` does not exist | `LogFile::with_cap(path2, SMALL)` | `Err(LogFileError::Create { path, source })` with `path == path2` and `source.kind() == NotFound`. `Display` is `cannot create the log file ` + `path2`. `dir` is still empty | CF1, CE7, 121 G3 | A |

## Acceptance tests without a process: the file under a cap

Cases 5 to 8 and 21 are the examples of section 6 of the specification. In them “the entries i to j” are `entry(i, 1000)` to `entry(j, 1000)` unless the case names another length, each appended with a call of its own.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 5 | Two logs with the cap `SMALL`, each in a folder of its own, each with the entries 0 to 64 | To the first: `append(entry(65, 525))`. To the second: `append(entry(65, 526))` | The first file is `HEADER` and the 66 entries, exactly 65 536 bytes: nothing was dropped. The second file is `header(16000)`, the entries 0 to 15, `note(65, 34000, 34)`, the entries 50 to 64 and `entry(65, 526)`: 31 597 bytes | CF3, CF4, CF6 | A |
| 6 | A log with the cap `SMALL` | Append the entries 0 to 64; read the file; append the entry 65; read the file | First `HEADER` and 65 entries, 65 011 bytes. Then, byte for byte: `header(16000)` (21 bytes), the entries 0 to 15, `note(65, 34000, 34)` (50 bytes: `2026-12-25T03:00:00.065Z gap bytes=34000 lines=34` and a line feed), the entries 50 to 64, the entry 65: 32 071 bytes. The version reads right: the entry 15 has the position 15 000, the note 16 000, the entry 50 the position 50 000, and the position to continue from is 66 000. `dir` holds only the log | CF4, CF7, CF8, CF11, CR1 | A |
| 7 | The log of case 6 after the entry 65 | Append the entries 66 to 98; read; append the entry 99; read | First 65 071 bytes: the file of case 6 and 33 more entries. Then `header(16000)`, the entries 0 to 15, `note(99, 68000, 68)`, the entries 84 to 98, the entry 99: 32 071 bytes. The version reads right, and the position to continue from is 100 000. The header is the same as after the first drop | CF4, CF5, CF7, CF8 | A |
| 8 | A log with the cap `SMALL` | Append `entry(0, 16414)`, `entry(1, 16414)`, `entry(2, 16414)`; read; append `entry(3, 16414)`; read | First 49 253 bytes. Then `header(0)` (17 bytes), `note(3, 49242, 3)` (49 bytes) and `entry(3, 16414)`: 16 480 bytes, with no entry between the header and the note and none between the note and the last entry. The version reads right: the note has the position 0 and the entry the position 49 242 | CF4, CF9 | A |
| 21 | A log with the cap `SMALL`. The entry 50 of this case is not `entry(50, 1000)` but the 1 000 bytes that `encode_line` appends for T0 + 50 ms, `Out`, `continued` true and a text of 970 bytes of `y` | Append the entries 0 to 65 | The file is that of case 6 with this entry 50 in the place of the other. `read_after` returns, directly behind the note, a line with `continued` true, the position 50 000 and that text: the entry that it continued was dropped, and it stays as it is | CF11, 015 F6.7 | A |

## Acceptance tests without a process: the replacement

Cases 9, 10 and 11 are the three tests that design review 2 of 015 (finding 2) asks of the writer for F7.4.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 9 | (a) A log with the cap `SMALL` and the entries 0 to 64. `old` is a handle opened for reading on `path`, and `before` the bytes of the file, 65 011. (b) A second log in a folder of its own with the entries 0 to 62, and a handle `old2` opened on it | (a) Append the entry 65, which drops; read through `old`; open a handle `mid` on `path` and append the entries 66 to 98; append the entry 99, which drops again; read through `old` and through `mid`. (b) One call of `append` with the entries 63, 64, 65 and 66 joined; read through `old2`; read the file | (a) Through `old`, both times: exactly `before`, byte for byte and of the same length. Through `mid`: the 65 071 bytes of case 7 before its second drop. (b) Through `old2`: `HEADER` and the entries 0 to 64, 65 011 bytes: the two entries of the call that fitted were written to the file before it was replaced. The file at the path is `header(16000)`, the entries 0 to 15, `note(65, 34000, 34)`, the entries 50 to 66: 33 071 bytes | CV2, CR1, CF10, 015 F7.4, F8.1 | A |
| 10 | A log with the cap `SMALL`. A second thread of the test, the reader, reads the whole file at `path` again and again, each time through a new open, until the first thread tells it to stop | The first thread appends generated entries (seed 9), one per call, until it has appended 20 000 and the reader has finished 2 000 reads; it gives up after 400 000 entries. Then it stops the reader and joins it | The reader made at least 2 000 reads, and the reference made more than 400 drops. Every read of the reader: has at most 65 536 bytes; begins with a header that `LogHeader::decode` accepts; when the header names a note at `g`, a line that `LogEntry::decode` gives as `LogEntry::Gap` begins `g` bytes behind the header; every other line that ends with a line feed is a `LogEntry::Line`; and the position to continue from, by `read_after` from the start, is not below that of the read before. After the join the version is right. The file `tmp` is never read by anything | CR6, CV1, CV6, CF6, CF12, 015 F7.4 | A |
| 11 | The log of case 6 after the entry 65, 32 071 bytes; a handle `h` opened for reading on `path` after that drop | For each of the entries 66 to 98: append it; read through `h`; read the file at `path` anew | Each time both reads are equal, and every read begins with the bytes of the read before it | CV3, CF3, 015 F7.2 | A |
| 12 | A log with the cap `SMALL`; after its creation the test writes 100 bytes of `z` to `tmp` | Append the entries 0 to 65 | All `Ok`. The file is the 32 071 bytes of case 6, and `dir` holds only the log: the file that was left at the temporary name was used and is gone | CR7 | A |

Case 10 is by number and not by time, as the swap cases of 135 and case 84 of 014 are: a correct file can fail it on no machine, because the name leads to a whole version at every moment, and a writer that gives the name to a file before it is complete, or that changes a file in place, is caught by one of 2 000 reads that fall among more than 400 drops. A read may end inside an entry that is being written; the bytes behind the last line feed are left out, as `read_after` does. A run that reaches the 400 000 entries with fewer than 2 000 reads has met the bound of the case, which is one of the scheduling of its two threads and not of the product, and the test says so; for this case the reference may keep a generated entry as its number and its length and make the bytes when it compares.

## Acceptance tests without a process: failures and checks

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 13 | (a) A log with the cap `SMALL`; after its creation the test creates a folder at `tmp`. (b) The same in a folder of its own | (a) Append the entries 0 to 64, each with a call of its own; `append(entry(65, 1000))`; then `append(entry(66, 30))` and `append(b"")`. (b) Append the entries 0 to 62; then one call with the entries 63, 64, 65 and 66 joined | (a) The first 65 calls are `Ok`. The next is `Err(LogFileError::Replace { path: p, source })` with `p == path` and `source.kind() == std::io::ErrorKind::IsADirectory`, and its `Display` is `cannot drop the middle of the log file ` + `path`. The file at `path` is `HEADER` and the entries 0 to 64, 65 011 bytes. `tmp` is still a folder and is empty. The two later calls are `Err(LogFileError::Append { .. })`, and the file is unchanged. (b) The call is `Err(LogFileError::Replace { .. })`, and the file is `HEADER` and the entries 0 to 64: the entries of the call that fitted are in it | CE5, CE6, CE7, CS6, CR1 | A |
| 14 | A log with the cap `SMALL` and the entries 0 to 64. Then the test renames the file at `path` to `dir/moved.log` and creates a folder at `path` | `append(entry(65, 1000))` | `Err(LogFileError::Replace { path: p, source })` with `p == path` and a source of the kind `IsADirectory`. `tmp` does not exist. `path` is still a folder and is empty. `dir/moved.log` is `HEADER` and the entries 0 to 64, 65 011 bytes | CE5, CE7 | A |
| 15 | Four logs with the cap `SMALL`, each in a folder of its own | First: `append(b"")`, then `append(entry(0, 16414))`. Second: `append` of the first 99 bytes of `entry(0, 100)`; then `append(entry(1, 100))`. Third: one call with `entry(0, 100)` followed by 16 414 bytes of `x` and a line feed. Fourth: one call with `entry(0, 100)` followed by the three bytes `abc` | First: both `Ok`; the file is `HEADER`, then `HEADER` and the entry, 16 425 bytes. Second, third and fourth: the first call named is `Err(LogFileError::Append { path: p, source })` with `p` the path of that log and `source.kind() == InvalidInput`, and the file is `HEADER`: nothing of the call was written. The second call of the second log is `Err(LogFileError::Append { .. })`, and the file is still `HEADER` | CE1, CE6 | A |
| 16 | Two logs with the cap `SMALL`, each in a folder of its own, each with the entries 0 to 64 | First: one call with `entry(65, 400)` followed by 199 bytes of `x` and a line feed. Second: `append(entry(65, 500))`; then `append(note(0, 1, 1))`, the 45 bytes of a note | First: `Err(LogFileError::Append { .. })` with a source of the kind `InvalidInput`; the file is `HEADER`, the entries 0 to 64 and `entry(65, 400)`, 65 411 bytes; the folder holds only the log. Second: the first call is `Ok`, the second is the same error, and the file is `HEADER`, the entries 0 to 64 and `entry(65, 500)`, 65 511 bytes | CE2 | A |

Cases 13 and 14 provoke the two failures of a replacement that a test can stage on both systems and for every user (specification, 9.2). In case 14 the `LogFile` goes on reading and writing its file through its handle after the test has moved it, so the drop gets as far as the rename, which the folder refuses.

## Acceptance tests without a process: generated

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 17 | For each of (cap 65 536, seed 1), (65 536, seed 2) and (100 000, seed 3): a log with that cap | Append 2 000 generated entries, each with a call of its own. After every call: the checks | After every call the version is right. After every call in which the reference made a drop, and after every 16th call, the version reads right. For a call in which the reference made a drop: before the call the file had more than `C − 16 414` bytes; after it the file has at most `2·Q + 119` bytes and the entry; and the bytes between the note and that entry are at most `Q`. Every run makes at least 50 drops | CF3, CF4, CF6, CF8, CF9, CF11, CV1, CC2 | A |
| 18 | For each of (cap 65 536, seed 4, 7 entries in a call), (65 536, seed 5, 64), (262 144, seed 6, 7) and (1 048 576, seed 7, 64): a log with that cap | Append generated entries, 3 000 for the first three and 6 000 for the last, with that many entries joined in every call and the rest in the last call. After every call: the checks | After every call the version is right. After every call in which the reference made a drop, and after the last, the version reads right. The run with the cap 1 048 576 makes at least 8 drops, each of which copies a head and a tail of more than 65 536 bytes | CF4, CF6, CF10, CF11, CR2 | A |
| 19 | A log with the cap `SMALL`. Two followers of the test, each with a position that starts at `LogPosition::START` | Append 3 000 generated entries (seed 8), 5 in every call. The quick follower runs `read_after(file, its position)` after every call, the slow one after every 100th call and after the last; each takes the returned position as its next | For every run of a follower: the returned position is not below the one it gave and is the sum of the lengths of all entries so far; every returned line has a position at or above the one given, the position that its entry has in the list, and its bytes; the lines come in the order of their positions. Over the whole run no follower gets the same line twice. The entries between the given and the returned position that a run does not return all have positions from `g` up to, and not including, `g + bytes` of the note of that version, and whenever there is such an entry the run returned the note. The slow follower is given the note at least once. In all versions that have a note, `g` is the same, and `bytes` and `lines` never get smaller | CF5, CF7, CF11, CF12, CV4, CV5, 015 F8.3 | A |
| 20 | `dir` is empty | `LogFile::create(path)`; append `entry(i, 16414)` for i from 0 to 3 199, each with a call of its own, and look at the length of the file after every call; read the first 24 bytes after the calls 3 193 and 3 194; at the end read the file | `cap()` is 52 428 800. The length is never above 52 428 800. After the call 3 193 it is 52 426 327 and the file begins with `HEADER`; after the call 3 194 it is 26 213 237 and the file begins with `header(13098372)`, 24 bytes; at the end it is 26 295 307. `read_after` from the start gives the entries 0 to 797 at the positions `16 414·i`, the note `LogGap { at: T0 + 3 194 ms, bytes: 26 229 572, lines: 1 598 }` at the position 13 098 372, and the entries 2 396 to 3 199 at the positions `16 414·i`; the position to continue from is 52 524 800. `dir` holds only the log | CF1, CF4, CF6, CK1, CV8, CC2 | A |

## Acceptance tests without a process: the step

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 22 | `step` is `StepStart::new(RunId::new(T0, 7), StepKey::Step(StepId::new("s").unwrap()), 1, "true", "/w", "/x/attempt-1.result.json")` with `.env` of `PATH` = `/usr/bin:/bin` and `TOKEN` = `tok-123-not-real`, then `.log_cap(65_536)`, `.log_file("/x/attempt-1.log")`, `.mask(["tok-123-not-real"])`, `.log_cap(1_048_576)` and `.grace(Duration::from_secs(10))`. The step is given no timeout (XC1), and it is given to nothing that could start it | `format!("{:?}")` and `format!("{:#?}")` of `step` and of `step.clone()` | It compiles: `log_cap` takes a `u64`, returns a `StepStart` and stands at any place among the other calls. None of the four texts holds `tok-123` or `/usr/bin`. `StepStart` is `Debug`, `Clone`, `Send` and `Sync` | CK2, CK7 | A |

Case 22 gives its step no timeout. Design 1 listed `.timeout(…)` among the calls of this step, against XC1, which lets no test of this task set a timeout; design 2 took the call out, and the test of the case (`wrapper_log_cap_pure/step.rs`, written between the two) is the case as it stands here. The comment at the head of that file speaks of the text of design 1. `.grace(…)` stays: a grace alone asks for no signal, no rule of section 8 names it, and the step is never started. That `log_cap` stands next to `timeout` as next to the other calls (CK2) is held by reading, in case 55, and by no test, and it needs none: the two calls set two members of the builder that no code relates, the wrapper reads the cap only where it creates the log (CK6), and the frozen tests of 120 and 122 that set a timeout run unchanged on a build with the cap (case 63).

## Conventions of cases 30 to 36

As in the test cases of 121, “Conventions of cases 51 to 74”, with these differences. The target has its own `support.rs`; it includes nothing of another target.

- `sb` is `Sandbox::new()`; T0 is `t0()`. The test is `#[tokio::test(flavor = "local")]`, and `launcher` is `pero_acceptance::launcher(&sb)`.
- `work` is the folder `work` and `attempt` the folder `attempt`, both below `sb.apps_root()` and created by the test. The result file is `attempt/attempt-1.result.json`, the log file is `attempt/attempt-1.log`, and `tmp` is `attempt/.attempt-1.log.tmp`.
- **“The step of COMMAND”** is `StepStart::new(RunId::new(t0(), 7), StepKey::Step(StepId::new("s").unwrap()), 1, COMMAND, <work>, <the result file>).env({"PATH": STEP_PATH}).log_file(<the log file>)`, followed by `.log_cap(…)` where the case names it.
- **“Start”**, **“the result”**, **“the wrapper ends with 0”** and “write `go-<r>.txt`” are as in 121. Every result is checked for its format, run id, step, attempt 1 and `started_at == T0`. Every case ends with “the wrapper ends with 0”.
- “Set the clock to T0 + n s” is `sb.clock().set(…)`.
- **The lines of a command.** `round(r)` is the 200 lines that the command writes in its round r, as entries: for the line i, `encode_line` with the time of the round, the stream `Err` for a round that goes to standard error and `Out` otherwise, `continued` false, and the text of the line: `e` or `o`, the number of the round, the number of the line and 48 dots, with one space between them. The time of round r is T0 + r s. `S(r)` is the sum of the bytes of the entries of the rounds 0 to r.
- **The reference** and **`read_after`** are those of the conventions of cases 1 to 22, written anew in this target.
- **A look at the log** reads the bytes of the log file anew and checks that they are a whole version: at most 65 536 bytes; a header that `LogHeader::decode` accepts; when it names a note at `g`, a line that begins `g` bytes behind the header and is a `LogEntry::Gap`; every other line that ends with a line feed is a `LogEntry::Line`. **The end of the log** at a look is the position to continue from that `read_after` gives from the start. Bytes behind the last line feed are an entry that is being written and are left out.
- **“Wait until the end of the log is p”** is `wait_for` with looks at the log. The wait ends at a look whose end of the log is p. A look whose end is above p, or below the end of the look before it, fails the case at once.
- **The final log** is the bytes of the log file after the wrapper has ended.

## The commands

The third column is what the command writes to one stream at most, which XC5 holds against the 65 536 bytes that an empty pipe takes.

| Name | Command | Writes to one stream | Ends by itself after |
| --- | --- | --- | --- |
| BOTH | `echo hello; echo oops >&2` | 6 bytes | at once |
| BIG | below | At most 11 490 bytes in a round, and the next round only after the test has seen this one in the log by its end; 91 520 bytes in all | About 2 s when the test answers. When it does not: 23 s, the 200 rounds that all its gates share, and then it leaves with the code 9 |
| GIVEUP | below | 11 290 bytes in a round. To standard error four rounds, each after the test has seen the one before in the log, 45 160 bytes in all; to standard output one round | About 1 s when the test answers. When it does not: 24 s as measured, and then it leaves with the code 9 |

BIG is the command of the same name of 121, word for word:

```text
n=0; r=0; while [ $r -lt 16 ]; do i=0; while [ $i -lt 200 ]; do if [ $r -lt 8 ]; then echo "e $r $i ................................................" >&2; else echo "o $r $i ................................................"; fi; i=$((i+1)); done; while [ ! -f go-$r.txt ] && [ $n -lt 200 ]; do sleep 0.1; n=$((n+1)); done; if [ ! -f go-$r.txt ]; then exit 9; fi; r=$((r+1)); done
```

GIVEUP, in one line:

```text
n=0; r=0; while [ $r -lt 5 ]; do i=0; while [ $i -lt 200 ]; do if [ $r -lt 4 ]; then echo "e $r $i ................................................" >&2; else echo "o $r $i ................................................"; fi; i=$((i+1)); done; if [ $r -lt 4 ]; then while [ ! -f go-$r.txt ] && [ $n -lt 200 ]; do sleep 0.1; n=$((n+1)); done; if [ ! -f go-$r.txt ]; then exit 9; fi; fi; r=$((r+1)); done; echo finished > done.txt
```

BIG writes 16 rounds of 200 lines, the rounds 0 to 7 to standard error and the rounds 8 to 15 to standard output, and waits after every round for the file `go-<round>.txt`. As entries a round has 17 090 bytes, and 17 290 from round 10 on; `S(15)` is 274 640.

GIVEUP writes five rounds of 200 lines: the rounds 0 to 3 to standard error, each followed by a wait for `go-<round>.txt`, and round 4 to standard output without a wait; then it writes `finished` to `done.txt` and ends with 0. As entries every round has 17 090 bytes: `S(0)` is 17 090, `S(1)` 34 180, `S(2)` 51 270, `S(3)` 68 360 and `S(4)` 85 450. All gates of a command share one budget of 200 rounds of a tenth of a second; a command whose file does not come within that budget writes nothing more and leaves with the code 9. Neither command leaves a process behind: every `sleep` runs in the foreground of the shell.

With the cap 65 536 the first entry that does not fit is the line 167 of round 3 in both commands: the file then has 65 533 bytes, the header and 767 entries.

## Acceptance tests with a real wrapper

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 30 | The step of BIG with `.log_cap(65_536)` | Start; then for every round r from 0 to 15: wait until the end of the log is `S(r)`; set the clock to T0 + (r + 1) s; write `go-<r>.txt`. Then the result; the wrapper ends with 0; the final log | Every look at the log found a whole version. `exited 0`, no `stop`, `log_stop` is `None`, `ended_at == T0 + 16 s`. The final log equals, byte for byte, the file of the reference with the cap 65 536 for the entries of `round(0)` to `round(15)` in this order; it has a note, and at most 65 536 bytes. The folder `attempt` holds the log file and the result file and nothing else | CW1, CW5, CK6, CF4, CF12, CR6, CV1, CS2 | A |
| 31 | The step of GIVEUP with `.log_cap(65_536)`. `stopped` is `HEADER` followed by the longest beginning of the entries of `round(0)` to `round(3)` that has at most 65 525 bytes | Start; wait until the end of the log is `S(0)`; create a folder at `tmp`; set the clock to T0 + 1 s; write `go-0.txt`; wait until the end is `S(1)`; set the clock to T0 + 2 s; write `go-1.txt`; wait until the end is `S(2)`; set the clock to T0 + 3 s; write `go-2.txt`; `wait_for` until the bytes of the log file are `stopped`, where a look that finds bytes that are not a beginning of `stopped` fails the case at once; set the clock to T0 + 4 s; write `go-3.txt`; the result; the wrapper ends with 0; the final log | `exited 0`, no `stop`, `log_stop == Some(LogStopCause::WriteFailed)`, `ended_at == T0 + 4 s`, and the text of the result file holds `"log_stop": "write_failed"` or the same without the space. `done.txt` in `work` is `finished` + line feed: the command ran to its end. The final log is exactly `stopped`: a header of 11 bytes, no note, whole entries, and a line feed at its end. `tmp` is still a folder and is empty. The folder `attempt` holds the log file, the result file and `tmp`, and nothing else | CS1, CS2, CS3, CS6, CW2, CW5, CE5, 019 M1 to M5, 121 J4 | A |
| 32 | The step of GIVEUP with `.log_cap(65_536)` | As case 31 without the folder at `tmp`, and with “wait until the end of the log is `S(3)`” in the place of the wait for `stopped` | `exited 0`, no `stop`, `ended_at == T0 + 4 s`: the `exit`, the `stop` and the two times of case 31. `log_stop` is `None`, and the text of the result file does not hold `log_stop`. `done.txt` is `finished` + line feed. The final log equals the file of the reference with the cap 65 536 for the entries of `round(0)` to `round(4)`, and it has a note. The folder `attempt` holds the log file and the result file and nothing else | CS2, CS3, CF4, 019 M3, M4 | A |
| 33 | (a) The step of BOTH. (b) In folders of its own, the step of BOTH with `.log_cap(u64::MAX)` | For each: Start; the result; the wrapper ends with 0; the final log | For each: `exited 0`, no `stop`, `log_stop` is `None`, and the text of the result file does not hold `log_stop`. The final log is `HEADER` and two lines, `hello` on `Out` and `oops` on `Err` in either order, 80 bytes | CK5, CS2 | A |
| 34 | The step of `echo hello`, built without `.log_file`, with `.log_cap(65_536)` | Start; the result; the wrapper ends with 0 | `exited 0`, `log_stop` is `None`. The folder `attempt` holds the result file and nothing else | CK4, CS2 | A |
| 35 | The step of `echo ran > ran.txt` with the log file `attempt/missing/attempt-1.log`, whose folder does not exist, and `.log_cap(65_536)` | Start; the result; the wrapper ends with 0 | `NotStarted { error }` with an `error` that begins with `cannot create the log file `; `ended_at == started_at == T0`; no `stop`; `log_stop` is `None`. `ran.txt` does not exist in `work` | CS2, CK6, CF1, 121 J1 | A |
| 36 | The step of GIVEUP with `.log_cap(1)` | As case 32 | As case 32: a cap below the smallest is the smallest. The final log equals the file of the reference with the cap 65 536 | CK3, CK5, CF1 | A |

In case 30 the entries of round 0 are read while the clock stands at T0, and the command writes round r + 1 only after the test has seen round r in the log, set the clock and written the file; so every entry of round r carries T0 + r s, the note of every drop carries the time of the entry that caused it, and the bytes of the final log are fixed, whatever the reads of the wrapper were. The reference of the test takes the time of the note from the entry, as CF4 says. As an explanation, and not as something the case asserts by number: the model of the design gives seven drops for BIG and a final log of 45 046 bytes with the header `pero-log 1 gap=16316`.

Case 31 is the test that 019 asks for: a failed append together with a result that is written. The folder is created after the test has seen round 0 in the log, so the log exists, and long before the first drop, which comes in round 3. That drop cannot create its temporary file, the wrapper gives the log up, and the log stays as it was: everything up to the last entry that fitted. From there the test can see nothing more in the log, so the command writes only what cannot block: the rest of round 3 is already written, 11 290 bytes into a pipe that was empty when the round began, and round 4 goes to the other pipe, which has held nothing so far. The command then ends by itself, and `done.txt` shows that it was neither stopped nor blocked. Cases 31 and 32 are the same step with and without the failure and assert the same `exit`, `stop` and times (019, section 13).

Each of these cases fails without leaving anything blocked. With a wrapper that does not read, round 0 never reaches the log, the first wait runs into the watchdog, and the command leaves with the code 9 when its budget is used up. With a wrapper that drops in spite of the folder, a look of case 31 finds bytes that are no beginning of `stopped` and fails at once; the command waits at its gate and then leaves. No wrapper of these cases waits on the clock (XC6).

## Unit cases

Inside `crates/pero-wrapper`. The tests of 120, 121 and 122 stay. None of these starts a process except case 46, which is in `real`.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 40 | A `StepStart` without `log_cap`; one with `.log_cap(65_536)`; one with `.log_cap(0)` then `.log_cap(u64::MAX)` | The JSON of the document | The first has no member `log_cap` and is the document of 121. The second has `"log_cap":65536`. The third has `18446744073709551615`: the last call wins and the builder applies no bound | CK2, CK3, 4.4 | U |
| 41 | The JSON of a document of the 121 form; one with `log_cap` 65536; one with `"log_cap":"65536"`, one with `-1`, one with `1.5`; one with an unknown member | Read each | The first two read, without a cap and with it. The others are rejected | CK5, 4.4 | U |
| 42 | `LogFile` in a temporary folder | Tests of the developer’s choice, among them: one generated comparison with a plain model as in case 17; one with a cap whose quarter is more than one block of the copy; the test of 121 that appends `one` + line feed, unchanged | Pass | CF4, CR2, CE3 | U |
| 43 | A `LogFile` with the cap 65 536 and a folder at the temporary name, as in case 13 | Append up to the drop, then once more | `Replace`, then `Append`; no file changed after the first error | CE5, CE6 | U |
| 44 | The capture of 121 over two scripted sources and a sink that fails at its second append (case 87 of 121); and the same with a sink that never fails | Run the capture and wait for its end with a bounded wait | With the failing sink the capture reports that the log was given up; both sources were read to their end, and the sink was called twice. With the other it reports that the log was not given up | CS1, CW1, CW2 | U |
| 45 | The function of `command.rs` that builds the step result | Build one result for a log that was given up and one for a log that was not, with the same other values | The first has `log_stop: Some(LogStopCause::WriteFailed)`, the second `None`; every other member is equal | CS2, CS3 | U |
| 46 | `real`: `run_wrapper` with a `ManualClock`, a document with a log file and without `log_cap`, the command `echo out; echo err >&2` (case 96 of 121) | Run | As before, and the result has `log_stop: None`. The command ends at once and leaves nothing behind | CS2, CK5 | U |
| 47 | The types | A function that asks for the traits | `LogFileError` is `Send + Sync + 'static`; `LogFile` is `Debug` | 4.3 | U |
| 48 | The capture with a sink that fails with `LogFileError::Replace` for a path of the test, and the logger of the unit tests (`trace`) | Run the capture with output that holds a made-up value | The logger got exactly one line at the level `warn` about the log. It holds the path and the step key, and neither a byte of the output nor the value | CW2, CY8 | U |

## Review cases

Made by the code reviewer, by reading.

| # | What is read | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 50 | `logfile.rs`, the write at the end | A write that the system took in part is continued. A failure gives `LogFileError::Append` with the path that the file was created with and the error of the system, for an entry that fits and for the entry behind a drop. No test of any kind produces this failure, as in 121, so the path is read with care. Nothing of what `append` is given is checked beyond CE1 and CE2 | CE3, CE4 | R |
| 51 | `logfile.rs`, the drop | The order is CR1: the entries in front are written first; the temporary file is created or emptied; the header, the head, the note and the tail are written to it; one rename; and only then anything is appended, to the new file. No write to the replaced file follows the rename, and its handle is closed. The rename is the only call besides the one of the creation that gives a file the name of the log. The unfinished file has the temporary name and no other. On a failure of the steps 2 to 4 the temporary file is removed when this call created or emptied it, and the first error is the one returned | CR1, CR6, CV6, CV7, CC3, CY4 | R |
| 52 | `logfile.rs`, the copy | The head and the tail are read through the handle that this value wrote the file with, at given offsets; the path is opened for reading nowhere; no handle is sought. A read that gives fewer bytes than the range still has fails the drop with an error of the kind `UnexpectedEof` and is not repeated without an end. One read or write is at most 65 536 bytes. No file that has the name of a log is truncated or written anywhere but at its end | CR2, CY3 | R |
| 53 | `logfile.rs` and `capture.rs` | `LogFile` holds numbers, a path and one handle, and no list, map or buffer that grows with the log; the buffer of the copy is at most 65 536 bytes and nothing of the middle is read. The capture calls `append` as before, once per read and once where a stream ends or is cut off, and has no new loop and no new wait | CR3, CC1, CC4, CW1, CW4, CW6, CY5 | R |
| 54 | `logfile.rs` | No `sync_all`, `sync_data` or flush to disk; no clock, no timer, no thread, no task; nothing of Tokio. It uses `std::fs`, `std::io`, `std::os::unix::fs::FileExt` and `pero_contracts::step_log` | CR4, CR5, CY2 | R |
| 55 | `command.rs` and, for its last sentence, `document.rs` | `LogFile::with_cap` stands where `LogFile::create` stood in the order of 121 G6, with the cap of the document or `DEFAULT_LOG_CAP`. `log_stop` is set in the one function that builds the result, from what the capture reported, and is `None` on every path on which no capture ran; the result is written after the capture has ended. Nothing of the cap or of a drop is written to any file but the log and its temporary file. In `document.rs`, `log_cap` sets the one member of the cap and reads or changes no other, and no other call of the builder reads or changes the cap: so it stands next to `timeout` as next to every other call, in any order | CK2, CK6, CS1, CS4, CS5, CW5, CW7, CY7 | R |
| 56 | Every `log::` line and every error that this task adds or changes | One `warn` line for a failed `append`, of whichever variant, with the path, the step key and the error of the system. No line for a drop that succeeded. No byte of the output and no value in any of them | CW2, CW3, CY8 | R |
| 57 | The documentation at the head of `crates/pero-wrapper/src/lib.rs` | It no longer says that a log has no size cap. It names `DEFAULT_LOG_CAP` and `StepStart::log_cap`, the head, the tail and the note, and `log_stop` for a log that was given up | CY9 | R |
| 58 | The tests of this task | They keep section 8: no signal, no `kill`, no timeout, no stop request, no command without an end or with a process left behind, no command that writes more to a stream than XC5 allows, no child outside the launcher, no value that could be real; the pure target names no launcher | XC1 to XC10 | R |
| 59 | `git diff main...HEAD -- tasks/121-wrapper-logs/` | Exactly the six changes of section 7.1 of the specification, each with its new text word for word; `test-cases.md` of 121 is unchanged | 7.1 | R |

## Commands, in this order

Run by the developer, each with its output sent to a file under `target/` (XC8).

| # | Command | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 60 | `cargo test -p pero-wrapper --lib -- --skip real::`, `cargo test -p pero-acceptance --test wrapper_logs_pure` and `cargo test -p pero-acceptance --test wrapper_log_cap_pure` | Green. These three are run first, and they are the only tests that are run on a tree with unfinished code | XC3 | C |
| 61 | `cargo test -p pero-wrapper` | Green, `real::` included; the unit tests of 120, 121 and 122 pass | all U, CW4 | C |
| 62 | `cargo test -p pero-acceptance --test wrapper_log_cap` | Green | cases 30 to 36 | C |
| 63 | `cargo test -p pero-acceptance --test wrapper_logs`, then `--test wrapper_run`, `--test wrapper_grace_group`, `--test state_logs` and `--test skeleton` | Green: the frozen tests pass unchanged | 9.4 | C |
| 64 | After each of 61, 62 and 63, and after 30 seconds: the looks of XC7 | Nothing that the session started. A process that is left is written down with its id and is not signalled | XC7 | C |
| 65 | `git diff --exit-code main...HEAD -- crates/pero-wrapper/src/sequence.rs crates/pero-wrapper/src/shell.rs crates/pero-wrapper/src/signals.rs crates/pero-wrapper/src/adopted.rs crates/pero-wrapper/src/launcher.rs crates/pero-wrapper/src/mask.rs crates/pero-wrapper/src/encoder.rs crates/pero-wrapper/Cargo.toml crates/pero Cargo.lock tests/acceptance/src tests/acceptance/Cargo.toml tests/acceptance/tests/wrapper_run tests/acceptance/tests/wrapper_logs tests/acceptance/tests/wrapper_logs_pure tests/acceptance/tests/wrapper_grace_group tests/acceptance/tests/state_logs` | No difference. The three dots compare with the commit at which the branch last took main, so a change that main got since then is not reported as one of this task | CY1, CY6, 9.4 | C |
| 66 | `grep -rn "std::thread\|spawn_blocking\|spawn_local\|tokio::spawn\|sync_all\|sync_data\|set_len\|SeekFrom\|unsafe_code\|target_os" crates/pero-wrapper/src` | Nothing outside `src/tests/`; on the tree at bb90e50 it prints six lines, all of them there. The command is run as this file has it, without `-E` and with a backslash in front of every bar, the form of case 129 of 121: with `-E` such a bar is a text to be found, and the command prints nothing on any tree | CY2, CY3, CY6, CR4, CR5 | C |
| 67 | `grep -c "Text of 123" tasks/121-wrapper-logs/spec.md` | 5 | 7.1 | C |
| 68 | `scripts/check.sh` | Green | CY6 | C |

## Integration cases

Run by the integration tester, each with its output sent to a file.

| # | Command | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 70 | The commands 60, 61, 62 and 63, in that order, with the looks of 64 | Green, and nothing left | all A, all U | I |
| 71 | `cargo test -p pero-acceptance --test wrapper_log_cap` ten times in a row, with the looks of 64 after every run that failed | Ten times green. A case that fails once and then passes is recorded as flaky, with its number | cases 30 to 36 | I |
| 72 | The command 65 | No difference | 9.4, CY1 | I |
| 73 | `scripts/check.sh` | Green | CY6 | I |

## Statements and the cases that check them

| Statement | Cases |
| --- | --- |
| CK1 | 1, 20 |
| CK2 | 22, 40, 55 |
| CK3 | 36, 40 |
| CK4 | 34 |
| CK5 | 33, 36, 41, 46 |
| CK6 | 30, 35, 55 |
| CK7 | 22 |
| CF1 | 2, 3, 4, 20, 35, 36 |
| CF2 | 2 |
| CF3 | 5, 11, 17 |
| CF4 | 5, 6, 7, 8, 17, 18, 20, 30, 32, 42 |
| CF5 | 7, 19 |
| CF6 | 5, 10, 17, 18, 20 |
| CF7 | 6, 7, 19 |
| CF8 | 6, 7, 17 |
| CF9 | 8, 17 |
| CF10 | 9, 18 |
| CF11 | 6, 17, 18, 19, 21 |
| CF12 | 10, 19, 30 |
| CR1 | 6, 9, 13, 51 |
| CR2 | 18, 42, 52 |
| CR3 | 53 |
| CR4 | 54, 66 |
| CR5 | 54, 66 |
| CR6 | 10, 30, 51 |
| CR7 | 12 |
| CE1 | 15 |
| CE2 | 16 |
| CE3 | 42, 50 |
| CE4 | 50 |
| CE5 | 13, 14, 31, 43 |
| CE6 | 13, 15, 43 |
| CE7 | 4, 13, 14 |
| CW1 | 30, 44, 53 |
| CW2 | 31, 44, 48, 56 |
| CW3 | 56 |
| CW4 | 53, 61 |
| CW5 | 30, 31, 55 |
| CW6 | 53 |
| CW7 | 55 |
| CS1 | 31, 44, 55 |
| CS2 | 30, 31, 32, 33, 34, 35, 45, 46 |
| CS3 | 31, 32, 45 |
| CS4 | 55 |
| CS5 | 55 |
| CS6 | 13, 31 |
| CV1 | 10, 17, 30 |
| CV2 | 9 |
| CV3 | 11 |
| CV4 | 19 |
| CV5 | 19 |
| CV6 | 10, 51 |
| CV7 | 51 |
| CV8 | 1, 20 |
| CC1 | 53 |
| CC2 | 17, 20 |
| CC3 | 51 |
| CC4 | 53 |
| CY1 | 65, 72 |
| CY2 | 54, 66 |
| CY3 | 52, 66 |
| CY4 | 51 |
| CY5 | 53 |
| CY6 | 65, 66, 68, 73 |
| CY7 | 55 |
| CY8 | 48, 56 |
| CY9 | 57 |
| XC1 to XC10 | 58, 60, 64 |
| 7.1, the amendments of 121 | 59, 67 |
| 9.4, the frozen tests | 63, 65, 72 |
| The three tests that 015 asks of the writer for F7.4 | 9, 10, 11 |
| The tests that 019 asks of 123 (its section 13) | 30, 31, 32 |
