# 121-wrapper-logs: test cases

Design iteration 1. The statements are those of `spec.md`: section 5 (B, O, V, M, G, H, J, I, Y) and section 7 (XL). “120 S6” is a statement of the 120 specification, “015 F6.8” one of the 015 specification.

Kinds:

- **A** acceptance test, written by the acceptance test author before development, from the specification and without reading the implementation. Frozen. Cases 1 to 45 are the new target `tests/acceptance/tests/wrapper_logs_pure/` and start no process. Cases 51 to 74 are the new target `tests/acceptance/tests/wrapper_logs/` and start a real `pero wrapper` through the launcher of the harness.
- **U** unit test, written by the developer inside `crates/pero-wrapper`.
- **C** a check of the code, made by the code reviewer by reading.
- **I** integration: a command that the developer and the integration tester run.

The numbers 46 to 50, 75 to 79 and 100 to 109 are not used.

## Safety rules for every test

Section 6 of the 120 specification (X1 to X11) and section 7 of this one (XL1 to XL10) bind every case here. In short:

- No test calls `pero_platform::send_signal`, and no test and no test command runs `kill`, `pkill` or `killall` (120 X2). A test asks the product to signal only a step that the test itself started and still holds (120 X3): cases 63 to 66 and 69, and nothing else.
- Cases 1 to 45 start no process at all and name neither `Launcher`, `launcher`, `Sandbox::start_daemon` nor `pero_exe` (XL2). They and the unit tests outside `real` are the only tests that may be run on a tree with unfinished code.
- Every command below ends by itself within 30 seconds, also when the test fails or the product does nothing, and so does everything that a command leaves behind (XL3). A process that a command leaves behind is never signalled.
- A real wrapper is started only through `pero_acceptance::launcher` and awaited only through `wait_for` and `pero_acceptance::wait_wrapper` (120 X10).
- No case stops a step in which a process outlives the shell (XL5), and no case writes more than 1 MiB into a log (XL6).
- Every value to mask is plainly made up (XL9).
- The output of a test run goes to a file (XL8), and after a run the session looks for leftovers as case 125 says (XL7).

## Conventions of cases 1 to 45

- T0 is the `Timestamp` `2026-12-25T03:00:00.000Z`, and “T0 + n s” is that time and n seconds. `Out` and `Err` are `LogStream::Out` and `LogStream::Err`.
- “The mask of v1, v2, …” is `Mask::new([v1, v2, …])`.
- **`masked(values, pieces)`**: `stream = Mask::new(values).stream()`; one empty `out`; `stream.push(piece, &mut out)` for every piece in order; `stream.finish(&mut out)`; the result is the bytes of `out`.
- **`ref_mask(values, stream)`** is code of the test, written from M2 in the plainest way: a flag per byte of the stream, set for every byte inside any place where the stream holds the bytes of a value that is not empty; then every longest run of flagged bytes becomes `***`.
- **The lines of `out`**: `out` is cut at line feeds; it must end with a line feed or be empty; every piece is given to `LogEntry::decode`, which must return a `LogEntry::Line`. A line is written here as (time, stream, continued, text).
- **`ref_entries(values, bytes)`** is code of the test, written from V1 to V4: `text = String::from_utf8_lossy(bytes)`; `ref_mask(values, text)`; cut at line feeds, where what follows the last line feed is a line only when it is not empty; every line becomes one entry, or, when it has more than 16 384 bytes, several: each takes as many whole characters as fit into 16 384 bytes, and all but the first are continued. The result is a list of (continued, text).
- **Generated** inputs come from a generator inside the test with a fixed seed, for example xorshift with the seed 0x9E3779B97F4A7C15, so every run tests the same inputs. The case says what is generated and how many.
- A temporary folder is `tempfile::tempdir()`.

## Acceptance tests without a process: the mask

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The mask of `s3cr3t-not-real` | `masked` of the one piece `pw=s3cr3t-not-real;` | `pw=***;` | M2, M4 | A |
| 2 | Every row of the table of M3 | `masked(values, [stream])` | The masked stream of the row, byte for byte. Each also equals `ref_mask`. `MASK_TEXT` is `***` | M1, M2, M3, 4.2 | A |
| 3 | Every row of M3, and the mask of `s3cr3t-not-real` with the stream `pw=s3cr3t-not-real; s3cr3t-not-real s3cr3t-not-re` | For every position `i` from 0 to the length of the stream: `masked(values, [stream[..i], stream[i..]])` | Every one equals the result of the undivided stream; for the last stream that is `pw=***; *** s3cr3t-not-re` | M4 | A |
| 4 | The same inputs as 3 | `masked` with one byte per piece | The same results | M4 | A |
| 5 | The mask of `secret`; `s` its stream; an empty `out` | `push` of `xxse`, `c`, `Q`, `secret`, `s`, then `finish`; after each call look at `out` and `s.held()` | After the calls in order: `xx` and 2; `xx` and 3; `xxsecQ` and 0; `xxsecQ` and 6; `xxsecQ***` and 1; `xxsecQ***s` and 0 | M5, M6, M7 | A |
| 6 | The mask of `ab` and `bcd`; its stream; an empty `out` | `push` of `ab`, `c`, `x`, then `finish` | After the calls in order: nothing and 2; `***` and 2; `***cx` and 0; `***cx` and 0. The replacement comes when the first byte of its run is settled, before the run is known to have ended | M5 | A |
| 7 | The mask of `s3cr3t-not-real`; its stream `s` | (a) `push` of `end s3cr3t-not-re`, look, `finish`. (b) Then, on the same `s`: `push` of `al`, `finish` | (a) After the push `out` is `end ` and `held()` is 13; after `finish` `out` is `end s3cr3t-not-re` and `held()` is 0. (b) `out` gained `al` and nothing else: the occurrence does not span the `finish` | M6 | A |
| 8 | (a) `Mask::default()`. (b) The mask of the empty value alone. (c) The mask of `abc`, the empty value and `abc` again. (d) The masks of `abc`, `b` and of `b`, `abc` | (a), (b): `longest()`, and `push` of `any bytes` with `held()` after it. (c), (d): `masked(…, [abc b ab])` | (a), (b): `longest()` is 0, the push appends `any bytes` whole, `held()` is 0. (c): `*** b ab` and `longest()` 3. (d): both give `*** *** a***` | M1, M5 | A |
| 9 | The mask of `é€`, `tok-121-not-real` and `ab` | `longest()` | 16: the lengths in bytes are 5, 16 and 2 | M1 | A |
| 10 | Generated: 20 000 rounds. A round takes one of the alphabets {`a`, `b`}, {`a`, `b`, `c`, a line feed} and {`a`, `é`, `€`, `*`, `b`}; 1 to 4 values of 1 to 5 letters; a stream of 0 to 23 letters | For every position `i`: `masked` with the stream divided at `i`. Then `masked` with pieces of 1 to 7 random bytes. After every `push` look at `held()` | Every result equals `ref_mask(values, stream)`. `held()` is never above `longest()`, and it equals the length of the longest end of the bytes pushed so far that is a beginning of a value | M2, M4, M5 | A |
| 11 | The mask of `é€` and `€a`; the stream `xé€a€ay` | (a) `masked` undivided. (b) One `push` per character, and after each call `std::str::from_utf8` of `out` | (a) `x***y`: the two values overlap in `é€a`, and `€a` follows directly, so all is one run. (b) `out` is valid UTF-8 after every call, and the end result is the same | M2, M8 | A |
| 12 | (a) The mask of 1 000 values, the texts `value-0000-not-real` to `value-0999-not-real`; the stream is `[value-0007-not-real] [value-0999-not-real] [value-1000-not-real]`. (b) The mask of one value, 4 096 times `a`; the stream is 100 000 times `a` | (a) `masked` undivided and with one byte per piece. (b) `masked` in pieces of 1 000 bytes, with `held()` after every push | (a) `[***] [***] [value-1000-not-real]` both ways. (b) `***`, and `held()` is 1 000, 2 000, 3 000, 4 000 after the first four pushes and 4 096 after every later one | M2, M4, M5, M9 | A |
| 13 | The mask of `tok-121-not-real`; its stream after `push` of `abc tok-121-` | `format!("{:?}")` and `format!("{:#?}")` of the mask and of the stream | No text holds `tok-121`, `not-real` or `abc` | I3 | A |

## Acceptance tests without a process: the encoder

`enc` is `LogEncoder::new(&mask)` for the mask the case names, or for `Mask::default()` when it names none. `out` is one `Vec<u8>` that every call of the case appends to, empty at the start unless the case says otherwise.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 14 | `enc` | `enc.push(T0, Out, b"hello\n", &mut out)` | `out` is exactly the 35 bytes `2026-12-25T03:00:00.000Z out hello` and a line feed | V3, V4, V6 | A |
| 15 | The mask of `s3cr3t-not-real` | The three calls of the table “The encoder alone” in section 6 of the specification | After the first call `out` is empty. After the second it is `2026-12-25T03:00:02.000Z out key=***` and a line feed. After the third, that and `2026-12-25T03:00:03.000Z out next` and a line feed | V2, V5, V6, V7 | A |
| 16 | `enc` | `push(T0, Out, b"par")`; `push(T0 + 5 s, Out, b"tial\nx\ny")`; `end(T0 + 9 s, Out)` | The lines: (T0 + 5 s, Out, false, `partial`), (T0 + 5 s, Out, false, `x`), (T0 + 9 s, Out, false, `y`). The first call appended nothing | V5, V6, V7 | A |
| 17 | The mask of `tok-121-not-real` | (a) `push(T0, Out, b"ab")`; `push(T0, Err, b"cd\n")`; `push(T0 + 1 s, Out, b"ef\n")`. (b) On a new `enc`: `push(T0, Out, b"tok-121-")`; `push(T0, Err, b"not-real\n")`; `end(T0, Out)`; `end(T0, Err)`. (c) On a new `enc`: `push(T0, Out, [0xE2, 0x82])`; `push(T0, Err, [0xAC, 0x0A])`; `end(T0, Out)` | (a) (T0, Err, false, `cd`), then (T0 + 1 s, Out, false, `abef`). (b) (T0, Err, false, `not-real`), then (T0, Out, false, `tok-121-`): a value in two streams is not one occurrence. (c) (T0, Err, false, U+FFFD), then (T0, Out, false, U+FFFD): the bytes of one stream do not complete a character of the other | V9 | A |
| 18 | `enc` | (a) `push(T0, Out, b"\n\n")`. (b) `push(T0, Out, b"")`. (c) On a new `enc`: `end(T0, Out)` and `end(T0, Err)` | (a) Two lines (T0, Out, false, the empty text). (b) Appends nothing. (c) Appends nothing | V4, V10 | A |
| 19 | `enc` | `push(T0, Out, b"a\r\n  b\t\0\x1b[1m \n\r\n")` | Three lines with the texts `a` + carriage return; two spaces + `b` + tab + NUL + ESC + `[1m` + space; one carriage return. Nothing is trimmed | V3, 015 W2 | A |
| 20 | `enc` | (a) `push(T0, Out, b"a\xFFb\n")`. (b) New `enc`: `push` of `[0xE2]`, then `[0x82]`, then `[0xAC, 0x0A]`. (c) New `enc`: `push` of `[0x61, 0xF0, 0x9F]`, then `end`. (d) New `enc`: `push` of `[0xF0, 0x9F, 0x61, 0xFF, 0xFF, 0x0A]`. (e) New `enc`: `push` of `[0xC3]`, then `push` of `[0x28, 0x0A]` | (a) `a` + U+FFFD + `b`. (b) One line with the text `€`; the first two calls append nothing. (c) One line `a` + U+FFFD, written by `end`. (d) One line: U+FFFD, `a`, U+FFFD, U+FFFD. (e) One line: U+FFFD, `(`. Every text equals `String::from_utf8_lossy` of the bytes of the case without the line feed | V1, V7 | A |
| 21 | Generated: 5 000 streams of 0 to 11 bytes from the bytes `61 0A C3 A9 E2 82 AC F0 9F 98 80 FF` | For every two positions `i ≤ j`: a new `enc`, `push` of the three parts, `end`; compare the list of (continued, text) of the lines | Equals `ref_entries(no values, stream)` | V1, V8 | A |
| 22 | `enc`; `line` is 16 384 times `x` | `push(T0, Out, line)`, look; `push(T0 + 1 s, Out, b"\n")`, look; `end(T0 + 2 s, Out)` | The first call appends nothing. The second appends one line (T0 + 1 s, Out, false, `line`). `end` appends nothing: no empty entry follows | V4, V5 | A |
| 23 | `enc`; `line` as in 22 | `push(T0, Out, line)`; `push(T0 + 1 s, Out, b"y")`, look; `push(T0 + 2 s, Out, b"\n")` | The second call appends (T0 + 1 s, Out, false, `line`): the entry is written when the first character that does not fit arrives. The third appends (T0 + 2 s, Out, true, `y`) | V4, V5, V6 | A |
| 24 | `enc` | `push(T0, Out, …)` of 16 383 times `x`, then `€€` and a line feed, in one call | Two lines: (T0, Out, false, 16 383 times `x`) and (T0, Out, true, `€€`). No character is cut | V4 | A |
| 25 | `enc` | `push(T0, Out, …)` of 20 000 times `z`; `push(T0 + 1 s, Out, …)` of 20 000 times `z`; `end(T0 + 2 s, Out)` | Three lines with texts of 16 384, 16 384 and 7 232 bytes; the first not continued, the others continued; the times T0, T0 + 1 s, T0 + 2 s | V4, V5, V7 | A |
| 26 | `enc` | `push(T0, Out, b"tail")`; `end(T0 + 1 s, Out)`; `push(T0 + 2 s, Out, b"new\n")` | (T0 + 1 s, Out, false, `tail`), then (T0 + 2 s, Out, false, `new`): after `end` the stream begins again | V7 | A |
| 27 | The mask of `s3cr3t-not-real` (15 bytes); `line` is 16 379 times `x`, the value, `tail` | `push(T0, Out, line + line feed)`. Also with these 16 399 bytes divided into two calls at every position from 16 370 to 16 398 | Two lines: 16 379 times `x` followed by `***` and `ta` (16 384 bytes), and `il`, continued. The texts joined hold no `s3cr3t` | I5, V2, V4, 015 F6.8 (a value across the cut of two entries) | A |
| 28 | The mask of `tok-121-not-real` | For every position `i` from 1 to 15: a new `enc`; `push(T0, Out, b"a " + value[..i])`; look; `push(T0 + 1 s, Out, value[i..] + b" b\n")` | The first call appends nothing. After the second: one line (T0 + 1 s, Out, false, `a *** b`) | I5, M4, 015 F6.8 (a value in two reads) | A |
| 29 | The mask of the value `first-not-real` + line feed + `second-not-real` | `push(T0, Out, …)` of `x`, line feed, the value, line feed, `y`, line feed. Also with one byte per call | Three lines: `x`, `***`, `y` | I5, 015 F6.8 (a value with a line feed) | A |
| 30 | The mask of `tok-121-not-real` | `push(T0, Out, b"last tok-121-not-re")`, look; `end(T0 + 1 s, Out)` | The push appends nothing. `end` appends (T0 + 1 s, Out, false, `last tok-121-not-re`): no value began there | M6, V7, 015 F6.8 (the end of a stream that looks like the beginning of a value) | A |
| 31 | The mask of the value line feed + `X-not-real` | `push(T0, Out, b"done\n")`; `push(T0 + 1 s, Out, b"more\n")`; `push(T0 + 2 s, Out, b"X-not-real!\n")`; `end(T0 + 3 s, Out)`, with a look after each | The first call appends nothing: the line feed may begin the value and is held back. The second appends (T0 + 1 s, Out, false, `done`). The third appends nothing. `end` appends (T0 + 3 s, Out, false, `more***!`) | V2, V5, M5 | A |
| 32 | `out` holds the 3 bytes `xyz` at the start | `push(T0, Out, b"a\nb\nc\n")` | `out` begins with `xyz`; behind it three lines, all with the time T0 | V6 | A |
| 33 | Generated: 3 000 rounds. A round takes 0 to 2 values of 1 to 4 letters from {`a`, `b`, `é`, a line feed}, and a stream of 0 to 30 parts from {`a`, `b`, `é`, `€`, a line feed, the byte `FF`, 16 380 times `x`}; the stream goes to `Out` | A new `enc` for the mask of the values; `push` in pieces of 1 to 9 000 random bytes; `end` | The list of (continued, text) equals `ref_entries(values, stream)`. Every text has at most 16 384 bytes and no line feed | V1, V2, V3, V4, V8, V11 | A |
| 34 | The round of 33 | The same stream to `Out` and another generated stream to `Err`, with the calls for the two streams alternating at random | The lines of each stream, taken apart by their marker, are those of 33 for that stream | V9 | A |
| 35 | The mask of `tok-121-not-real`; `enc` after `push(T0, Out, b"output-bytes tok-121-")` | `format!("{:?}")` and `format!("{:#?}")` of `enc` | No text holds `tok-121`, `not-real` or `output-bytes` | I3 | A |

## Acceptance tests without a process: the file and the step

`dir` is a temporary folder and `path` is `dir/attempt-1.log`. `HEADER` is the 11 bytes `pero-log 1` + line feed. `e1` is the 35 bytes of case 14 and `e2` is `2026-12-25T03:00:01.000Z err oops` + line feed.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 36 | `dir` is empty | `LogFile::create(path)` | `Ok`. The file at `path` holds exactly `HEADER`. `dir` holds that one entry: `dir/.attempt-1.log.tmp` does not exist | G1, G2, G8 | A |
| 37 | `log` from 36 | `log.append(e1)`; read; `log.append(b"")`; `log.append(e2)`; read | All `Ok`. The file is `HEADER` + `e1`, then `HEADER` + `e1` + `e2` | G4 | A |
| 38 | `log` from 36; a handle `h` opened for reading on `path` after `create` | Four times: `log.append` of one more line; read all bytes through `h` from its start, and read the file at `path` anew | Each time both reads are equal, and every read begins with the bytes of the read before it | G1, G4, G5, 015 F7.2 | A |
| 39 | `path` holds the 6 bytes `stale` + line feed; a handle `old` opened for reading on it | `LogFile::create(path)`; `append(e1)` | The file at `path` is `HEADER` + `e1`. All the bytes read through `old` are still `stale` + line feed | G2, 015 F7.2 | A |
| 40 | `dir/.attempt-1.log.tmp` holds 100 bytes of `z` | `LogFile::create(path)` | `Ok`; the file at `path` is `HEADER`; the temporary file does not exist | G1 | A |
| 41 | `path2` is `dir/missing/attempt-1.log`; the folder `missing` does not exist | `LogFile::create(path2)` | `Err(LogFileError::Create { path, source })` with `path == path2` and `source.kind() == NotFound`. `Display` of the error is `cannot create the log file ` + `path2`. `dir` is still empty | G3, 4.5 | A |
| 42 | — | `LogFile::create` of the path `/` and of the empty path | Both `Err(LogFileError::Create { .. })` with a source of the kind `InvalidInput` | G3 | A |
| 43 | `path` is a folder that holds one file `keep.txt` | `LogFile::create(path)` | `Err(LogFileError::Create { .. })`. The folder and `keep.txt` are as they were, and `dir/.attempt-1.log.tmp` does not exist | G3 | A |
| 44 | `log` from 36; `enc` with the mask of `tok-121-not-real` | `push(T0, Out, b"a tok-121-not-real\n")`, `push(T0 + 1 s, Err, b"b\n")`, `end` of both; `log.append(&out)`. Then read the file as section 5.9 of the 015 specification says, from the position 0 | `LogHeader::decode` gives a header without a note and the length 11. The entries are (T0, Out, false, `a ***`) at the position 0 and (T0 + 1 s, Err, false, `b`) at the position 35, and the position to continue from is 66 | G4, G5, V11, 015 F1, F2 | A |
| 45 | `step` is `StepStart::new(RunId::new(T0, 7), StepKey::Step(StepId::new("s").unwrap()), 1, "true", "/w", "/x/attempt-1.result.json")` with `.env` of `PATH` = `/usr/bin:/bin` and `TOKEN` = `tok-121-not-real`, `.log_file("/x/attempt-1.log")`, `.mask(["tok-121-not-real", "other-not-real"])` | `format!("{:?}")` and `format!("{:#?}")` of `step`; and `step.clone()` | Neither text holds `tok-121`, `other-not-real` or `/usr/bin`. `StepStart` is `Debug`, `Clone`, `Send` and `Sync`: the test compiles a function that asks for these | I2, 4 | A |

## Conventions of cases 51 to 74

As in the test cases of 120, “Conventions of the acceptance tests”, with these differences. The target has its own `support.rs`; it does not include the one of `wrapper_run`.

- `sb` is `Sandbox::new()`; T0 is `t0()`. The test is `#[tokio::test(flavor = "local")]`, and `launcher` is `pero_acceptance::launcher(&sb)`.
- `work` is the folder `work` and `attempt` the folder `attempt`, both below `sb.apps_root()` and created by the test. The result file is `attempt/attempt-1.result.json` and the log file is `attempt/attempt-1.log`.
- **“The step of COMMAND”** is `StepStart::new(RunId::new(t0(), 7), StepKey::Step(StepId::new("s").unwrap()), 1, COMMAND, <work>, <the result file>).env({"PATH": STEP_PATH}).log_file(<the log file>)`, followed by `.mask(…)`, `.timeout(…)` and `.grace(…)` where the case names them, and with more variables in the environment where the case names them.
- **“Start”**, **“the result”**, **“the wrapper ends with 0”**, “wait for `x.txt`”, “write `go.txt`” and “move the clock by d” are as in 120. Every result is checked for its format, run id, step, attempt 1 and `started_at == T0`. Every case ends with “the wrapper ends with 0” unless it says otherwise.
- **“The log”** is read as section 8.3 of the specification says: the whole file; the first 11 bytes are the header, and `LogHeader::decode` gives no note; every piece that ends with a line feed is a `LogEntry::Line`; bytes after the last line feed are left out. It is a list of lines (time, stream, continued, text). **“The final log”** is the log read after the wrapper has ended; the file then ends with a line feed or is the header alone.
- “The `out` lines” and “the `err` lines” are the lines of one stream, in the order of the file.
- “Wait until the log has n lines” is `wait_for` until the log, read anew at every look, has at least n lines.

## The commands

| Name | Command | Ends by itself after |
| --- | --- | --- |
| BOTH | `echo hello; echo oops >&2` | at once |
| COUNT | `i=0; while [ $i -lt 200 ]; do echo line-$i; echo e-$i >&2; i=$((i+1)); done` | at once |
| STEPS | `echo one; i=0; while [ ! -f go1.txt ] && [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done; echo two >&2; i=0; while [ ! -f go2.txt ] && [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done; echo three` | 23 s: two gates of 100 rounds (200 rounds took 23 s in 120) |
| NOEND | `printf 'no newline'` | at once |
| LONG | `printf '%020000d\n' 0` | at once |
| BYTES | `printf 'a\377b\n'` | at once |
| BIG | `i=0; while [ $i -lt 2500 ]; do echo "e $i ................................................"; i=$((i+1)); done >&2; i=0; while [ $i -lt 2500 ]; do echo "o $i ................................................"; i=$((i+1)); done` | about a second |
| STDIN | `if read line; then echo data > stdin.txt; else echo eof > stdin.txt; fi` | at once |
| LASTWORDS | `echo last words >&2; exit 3` | at once |
| TOKEN | `echo "token=$TOKEN"; echo "again $TOKEN" >&2; echo plain` | at once |
| PARTS | `printf 'A tok-121-'; echo ready > ready.txt; i=0; while [ ! -f go.txt ] && [ $i -lt 200 ]; do sleep 0.1; i=$((i+1)); done; printf 'not-real B\n'` | 23 s |
| SLEEPLOG | `echo before; echo ready > ready.txt; exec sleep 25` | 25 s |
| TRAPLOG | `trap 'wait; echo stopping; exit 7' TERM; sleep 25 & echo ready > ready.txt; wait` | 25 s |
| STUBBORNLOG | `trap 'echo term > term.txt' TERM; echo begin; (trap '' TERM; echo ready > ready.txt; exec sleep 25) & wait; wait; wait` | 25 s |
| EARLY | `echo started > started.txt; exec sleep 25` | 25 s |
| SOON | `echo first; (sleep 1; echo late) & exit 0` | 1 s |
| HOLDER | `echo before; (sleep 20; echo late) & echo done` | 20 s: the process it leaves behind |
| RAN | `echo ran > ran.txt` | at once |

The lines of BIG have 48 dots. SLEEPLOG, TRAPLOG, STUBBORNLOG and EARLY are SLEEP, TRAP, STUBBORN and EARLY of 120 with one `echo` to the output added; what they do under a stop is described there. SOON and HOLDER leave a process behind that holds the two pipes: the one of SOON ends after a second, the one of HOLDER after 20 seconds, when it writes into a pipe that nobody reads and ends. No command depends on whether the shell replaces itself with its last command (120, section 7.4).

## Acceptance tests with a real wrapper: the capture

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 51 | The step of BOTH | Start; the result; the wrapper ends with 0; the final log | `exited 0`, no `stop`. The log has two lines, in either order: (T0, Out, false, `hello`) and (T0, Err, false, `oops`). The file is the header and these two lines, 80 bytes | O1, O4, O6, G6, 4.7 | A |
| 52 | The step of `exit 0` | As 51 | `exited 0`. The log file is exactly the 11 bytes of the header | G7, G8 | A |
| 53 | The step of COUNT | As 51 | The `out` lines are `line-0` to `line-199` in this order, and the `err` lines are `e-0` to `e-199` in this order: 400 lines, all with the time T0, none continued | O3, O4, O5 | A |
| 54 | The step of STEPS | Start; wait until the log has 1 line; move the clock by 5 s; write `go1.txt`; wait until the log has 2 lines; move the clock by 4 s; write `go2.txt`; the result; the final log | At the first wait the log is [(T0, Out, false, `one`)], and at the second it has gained (T0 + 5 s, Err, false, `two`). The final log is exactly these two and (T0 + 9 s, Out, false, `three`), in this order. `exited 0`, `ended_at == T0 + 9 s` | O4, O5, V6, G9, D3 | A |
| 55 | The step of NOEND | As 51 | The log is [(T0, Out, false, `no newline`)], and the file ends with a line feed | V7, O6 | A |
| 56 | The step of LONG | As 51 | Two lines: (T0, Out, false, 16 384 times `0`) and (T0, Out, true, 3 616 times `0`) | V4 | A |
| 57 | The step of BYTES | As 51 | One line with the text `a`, U+FFFD, `b` | V1 | A |
| 58 | The step of BIG | As 51 | The `err` lines are the 2 500 lines `e 0 …` to `e 2499 …` in order, and the `out` lines the 2 500 lines `o 0 …` to `o 2499 …` in order, each with its 48 dots. Nothing is missing, and the command was not blocked by the pipe it did not fill first | O3, O5, O8 | A |
| 59 | The step of STDIN | As 51 | `exited 0`; `stdin.txt` in `work` is `eof` + line feed; the log file is the header alone | O1 | A |
| 60 | The step of LASTWORDS | As 51 | `exited 3`, no `stop`. The log is [(T0, Err, false, `last words`)] | O6, H5 | A |
| 61 | The step of TOKEN, with the variable `TOKEN` = `tok-121-not-real` in the environment and `.mask(["tok-121-not-real"])` | As 51; then read the bytes of every file in `attempt` | The `out` lines are `token=***` and `plain`; the `err` line is `again ***`. No file in `attempt` holds the bytes `tok-121-not-real` | I5, B1, O4 | A |
| 62 | The step of PARTS with `.mask(["tok-121-not-real"])` | Start; wait for `ready.txt`; read the bytes of the log file; write `go.txt`; the result; the final log | At the first read the file is the header alone. The final log is [(T0, Out, false, `A *** B`)], and the bytes of the file hold neither `tok-121-` nor `not-real` | I5, V5, M5 | A |

In case 54 the first entry is in the file before the test moves the clock, so its time is T0; the command writes `two` only after the test has moved the clock and written `go1.txt`, so the wrapper reads it at T0 + 5 s. The same holds for `three`.

## Acceptance tests with a real wrapper: stopping, and processes left behind

Timeout `1m` and grace `10s` where a case names a timeout.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 63 | The step of SLEEPLOG, timeout `1m` | Start; wait for `ready.txt`; wait until the log has 1 line; move the clock by 60 s; the result; the final log | `signaled 15`, `stop` `timeout`, `ended_at == T0 + 60 s`. The log is [(T0, Out, false, `before`)] | O7, H1, H5, 120 T3 | A |
| 64 | The step of TRAPLOG, timeout `1m` | Start; wait for `ready.txt`; move the clock by 60 s; the result; the final log | `exited 7`, `stop` `timeout`, `ended_at == T0 + 60 s`. The log is [(T0 + 60 s, Out, false, `stopping`)]: output that is written during the stop is captured | O3, O7 | A |
| 65 | The step of STUBBORNLOG, timeout `1m`, grace `10s` | Start; wait for `ready.txt`; wait until the log has 1 line; move the clock by 60 s; wait for `term.txt`; move the clock by 10 s; the result; the wrapper ends with 0; the final log | `signaled 9`, `stop` `timeout`, `ended_at == T0 + 70 s`. The log is [(T0, Out, false, `begin`)]. The wrapper ends although the clock is not moved again: after the kill the pipes end | O3, O7, H1 | A |
| 66 | The step of EARLY, no timeout | Start; at once `started.stopper().request_stop()`; then `status = pero_acceptance::wait_wrapper(started).await` | The request returns `Ok(Sent)`. Then one of two: (i) `status` has the code 0, the result holds `signaled 15` with `stop` `requested`, and the log file is the header alone; or (ii) `status` has no code and the signal 15, and neither the result file, nor the log file, nor `.attempt-1.log.tmp`, nor `started.txt` exists | G6, 4.7, 120 R2, R3, R5 | A |
| 67 | The step of SOON | Start; the result; the wrapper ends with 0; the final log. The clock is not moved | `exited 0`, no `stop`, `ended_at == T0`. The `out` lines are `first` and `late`, both with the time T0: the capture went on until the pipes ended, and `ended_at` did not wait for it | H1, H2, H3 | A |
| 68 | The step of HOLDER | Start; wait until the log has 2 lines; then `wait_for` the result file, moving the clock by `LOG_DRAIN` at every look that does not find it; the wrapper ends with 0; the final log | `LOG_DRAIN` is `Duration::from_secs(1)`. `exited 0`, no `stop`, `ended_at` is T0 or later. The final log is exactly [`before`, `done`], both `out`: `late` is not in it. The wrapper has ended while the process that the command left behind still runs | H3, H4, H5, D6, 4.2 | A |
| 69 | The step of SLEEPLOG, no timeout | Start; `stopper = started.stopper()`; wait for `ready.txt`; `stopper.request_stop()`; the result; the final log | `Ok(StopRequest::Sent)`. `signaled 15`, `stop` `requested`, `ended_at == T0`. The log is [(T0, Out, false, `before`)] | O7, 120 R5 | A |

In cases 63 and 65 the test waits for the line in the file before it moves the clock, so the time of that line is T0: the wrapper has read it. In case 64 the command writes `stopping` only after the termination signal, which the wrapper sends at T0 + 60 s, and the clock is not moved again.

Case 66 has two right outcomes, as case 20 of 120 has, because the request races with the start of the wrapper; any third outcome fails.

Case 68: a wrapper that waits for the pipe without a bound ends only when the process of HOLDER ends, after 20 seconds, and then `late` is in the log, so the case fails. The case moves the clock at every look because it cannot see the moment at which the shell is collected (specification, 8.2).

### What 122 changes

Nothing in the cases above: no case stops a step in which a process outlives the shell (XL5).

| Cases | Why they hold with 122 as they are |
| --- | --- |
| 51 to 62, 67, 68 | Nothing is stopped |
| 63, 66, 69 | The command is one process, the shell itself. When it has ended, its group is empty |
| 64 | The trap waits for the `sleep` before the shell exits. When the shell has ended, its group is empty |
| 65 | The grace passes while the shell still runs. The kill of the group comes at the end of the grace in both designs |

### What 123 changes

Nothing: no case writes more than 1 MiB into a log (XL6). The largest logs are those of case 58, about 430 KiB, and of cases 33 and 34.

## Acceptance tests with a real wrapper: failures

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 70 | The step of RAN, with the working directory `work/missing`, which does not exist | Start; the result; the wrapper ends with 0 | `NotStarted` with an error text that is not empty and is one line; `ended_at == started_at == T0`; no `stop`. The log file is exactly the header | G7, G8, 120 E3 | A |
| 71 | The step of RAN, with the log file `attempt/missing/attempt-1.log`, whose folder does not exist | Start; the result; the wrapper ends with 0 | `NotStarted { error }`: `error` begins with `cannot create the log file `, the path of the log and `: `, goes on with at least one more character, and holds no line feed. `ended_at == started_at == T0`; no `stop`. `ran.txt` does not exist in `work`, and nothing exists at the path of the log | J1, J5 | A |
| 72 | The log file exists and holds `stale` + line feed; the test holds a handle `old` opened for reading on it. The step of BOTH | Start; the result; the wrapper ends with 0; the final log; read all through `old` | The final log has the two lines of case 51. `old` still gives `stale` + line feed | G2, G6 | A |
| 73 | The step of BOTH built without `.log_file`, with `.mask(["hello"])` | Start; the result; the wrapper ends with 0 | `exited 0`. The folder `attempt` holds the result file and nothing else | B2, B3, D1 | A |
| 74 | The step of COUNT | Start; `wait_for` until the result file exists, and read the bytes of the log file at that look; the wrapper ends with 0; read the bytes again | The two reads are equal, end with a line feed and hold 400 lines | H5 | A |

## Unit tests

Inside `crates/pero-wrapper`. The tests of 120 stay. A test that hands the real sender to the product lives in the module `real` (120 X6). Tests 83 to 92 give the capture two pipes in memory, a `ManualClock`, a sink and, where the case says so, the scripted shell and the recorder of 120 K6, and start no process (Y4).

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 80 | A `StepStart` without `log_file` and `mask`; one with both; one with `mask` of an empty list | The JSON of the document | The first has neither member; the second has `log_file` as a string and `mask` as a list of strings; the third has no member `mask` | B2, 4.6 | U |
| 81 | The JSON of a document of the 120 form; one with `log_file` only; one with an unknown member | Read each | The first two read, with no log and with a log and no value; the third is rejected | B4, 4.6 | U |
| 82 | A `StepStart` | `log_file("/a")` then `log_file("/b")`; `mask(["x"])` then `mask(["y", "z"])`; then `env`, `timeout`, `grace` | The document has `/b` and the values `y`, `z`; the other members are those that were set | B1 | U |
| 83 | The capture over two pipes in memory, a `ManualClock` at T0, a sink that records every append | Write `a` + line feed to the first; wait until the sink has it; set the clock to T0 + 3 s; write `b` + line feed to the second; close both | The sink got two appends: the entry (T0, Out, `a`), then (T0 + 3 s, Err, `b`). The capture ends, and the clock has no pending sleep | O4, O5, O6, H1, Y2 | U |
| 84 | As 83; the shell is reported as collected at T0 + 1 s while both pipes are open | Wait for the pending sleep; write `late` + line feed; wait until the sink has it; move the clock by 1 s | `next_deadline()` is T0 + 2 s. The entry `late` is in the sink. After the move the capture ends with both pipes still open on the other side | H3, H7 | U |
| 85 | As 84, with the mask of `tok-121-not-real`; before the move the first pipe got `x tok-121-not` and the second `no end` | Move the clock by 1 s | The sink gets, with the time of the end, the entries `x tok-121-not` and `no end`: what the mask held back and a line without its end are written as at the end of a stream | H3, M6, V7 | U |
| 86 | As 84; both pipes are closed before the clock is moved | — | The capture ends without the clock; the sleep is dropped | H1 | U |
| 87 | The capture with a sink that fails at its second append | Write three lines with a pause between them, then 200 000 more bytes to each pipe, then close both | The sink was called twice and never again. Both writers finish: the capture went on reading. The capture ends without an error | J3, J4, J5 | U |
| 88 | The capture; the first source returns an error at its second read | Write to the second, close it | The first stream is ended at the error, with what it had as entries; the second is read to its end | O6 | U |
| 89 | The capture next to the stop sequence, with the scripted shell and the recorder of 120 K6; the first source is `tokio::io::repeat` cut off only when the test says so; a deadline at T0 + 60 s | Move the clock by 60 s | The recorder gets `Terminate→Group`: a source that is always ready does not keep the sequence from its deadline. The test then lets the scripted shell end and ends the source | O7 | U |
| 90 | As 84, with the listener for a stop request of 120 | Report a stop request after the shell was collected | The recorder stays empty, and the deadline of the sleep stays T0 + 2 s | H4, H6 | U |
| 91 | `run_with` with an installation of listeners that fails (120 K7), a recorder, and a document with a log file in a temporary folder | Run | The result is `NotStarted` with the text of 120 R4. The log file exists and is the header. The recorder is empty | G7, J2 | U |
| 92 | `run_with` with working listeners, a recorder, a document whose log file lies in a folder that does not exist and whose command would write a file | Run | `Ok(())`. The result is `NotStarted` with the text of J1. The file of the command does not exist, and the recorder is empty | J1, J5 | U |
| 93 | The mask | Tests of the developer’s choice for its parts, and one generated test against the definition as in case 10 | Pass | M2, M9 | U |
| 94 | The encoder | Tests of the developer’s choice for its parts; among them, that it holds at most 3 bytes of a character and at most 16 384 bytes of an entry while a stream of 100 000 bytes without a line feed is pushed | Pass | V1, V5, section 3 | U |
| 95 | The capture with a scripted shell whose `try_collect` returns an error (120 E6) | Run | `WrapperError::Wait`. The sink got no append after the error | H8 | U |
| 96 | `real`: `run_wrapper` with a `ManualClock`, a document with a log file, the command `echo out; echo err >&2` | Run | `Ok(())`; the result is `exited 0`; the log has the two lines with their markers. The command ends at once and leaves nothing behind | O1, O2, XL4 | U |
| 97 | `real`: the same with a working directory that does not exist | Run | The result is `NotStarted`; the log file is the header alone | G8 | U |
| 98 | `real`: case 65 of 120, a step without a log file | Unchanged | Passes as before | 120 C2, D1 | U |
| 99 | The types | A function that asks for the traits | `LogFileError` is `Send + Sync + 'static`; `StepStart` is `Debug + Clone + Send + Sync` | 4, 4.5 | U |

## Checks of the code

Made by the code reviewer.

| # | What is read | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 110 | The whole crate outside its tests | No `std::thread`, `spawn_blocking`, `spawn_local`, `tokio::spawn`. The capture is polled inside the future of `run_wrapper` | Y1, D5 | C |
| 111 | The capture | The time comes only from `clock.now()`, once per read and once per end of a stream; the only wait is `clock.sleep_until` for the bound of H3 | Y2, H7 | C |
| 112 | The capture, the mask, the encoder, the file | They name no sender, no `Signal`, no `SignalTarget`. The rules K1 to K7 of 120 hold as before: one function names `send_signal`, one names `tokio::signal::unix::signal`, the `Child` of the shell is not dropped before it is collected | Y3, H4, XL1 | C |
| 113 | The capture | It takes its sources, its sink, the clock and the moment of the collection as values (Y4). One read is at most 65 536 bytes. Nothing is kept between two reads but the encoder | Y4, O3, O4, O8 | C |
| 114 | The mask | No table with an entry per byte value in every state; the memory per byte of a value is within M9; a match does not walk over the bytes it covers, so the work per byte does not grow with the length of a value | M9 | C |
| 115 | The file | Only `std::fs` and `std::io`. No truncation of a log, no seek, no write but at the end, no second rename, no `sync_all`, `sync_data` or `flush` to disk. The one handle of `create` is the one that appends | G1, G5, G10, Y5 | C |
| 116 | The start of the shell | For a step with a log file: two pipes and `/dev/null` for standard input; for a step without one: three times `/dev/null`, as before. The pipes and the log file are opened through `std` and Tokio and nothing changes how a started program inherits them | O1, O2, Y7 | C |
| 117 | Every `log::` line and every error of the crate | None holds a value to mask, a value of the environment, the command, or a byte of the output. No `{:?}` of the document or of the environment | I1, I4, Y8, 120 S13 | C |
| 118 | The order in `run_with` | Input, listeners, creation of the log, `started_at`, shell; the result is written after the capture has ended and the log is closed | G6, G7, H5 | C |
| 119 | The crate, its manifest, `Cargo.lock` | No `unsafe`, no `cfg(target_os)`, neither of the texts `unsafe_code` and `target_os` under `src`, nothing of the system beyond `std` and Tokio, no new dependency, no new feature, `Cargo.lock` unchanged | Y6, section 9 | C |
| 120 | The diff of the branch against main | No line of `tests/acceptance/src/**`, `tests/acceptance/tests/wrapper_run/**`, `tests/acceptance/Cargo.toml` or `crates/pero/**` is changed. No unit test of 120 was removed | 8.5, section 9 | C |
| 121 | The tests of this task | They keep section 7: no signal, no `kill`, no test command without an end, no value that could be real, the pure target names no launcher | XL1 to XL10 | C |

## Integration

Run by the developer and by the integration tester, in this order, each with its output sent to a file under `target/` (XL8).

| # | Command | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 122 | `cargo test -p pero-wrapper --lib -- --skip real::` and `cargo test -p pero-acceptance --test wrapper_logs_pure` | Green. These two are run first, and they are the only tests that are run on a tree with unfinished code | XL2, 120 X7 | I |
| 123 | `cargo test -p pero-wrapper` | Green, `real::` included | all U | I |
| 124 | `cargo test -p pero-acceptance --test wrapper_logs`, then `--test wrapper_run` and `--test skeleton` | Green. The frozen tests of 120 and of 020 pass unchanged | all A, 8.5 | I |
| 125 | After each of 123, 124 and 127, and after 30 seconds: `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl pero_wrapper-`, `pgrep -fl wrapper_logs-` | Nothing that the session started. A process that is left is written down with its id and is not signalled | XL7, 120 X9 | I |
| 126 | `git diff --exit-code main -- tests/acceptance/src tests/acceptance/tests/wrapper_run tests/acceptance/Cargo.toml crates/pero Cargo.lock` | No difference | 8.5, section 9 | I |
| 127 | `cargo test -p pero-acceptance --test wrapper_logs` ten times in a row, with the look of 125 after every run that failed | Ten times green. A case that fails once and then passes is recorded as flaky, with its number | cases 54, 66, 68 | I |
| 128 | `scripts/check.sh` | Green | Y6 | I |
| 129 | `grep -rn "unsafe_code\|target_os\|spawn_blocking\|spawn_local\|std::thread" crates/pero-wrapper/src` | Nothing outside the tests | Y1, Y6 | I |

## Which case checks which statement

| Statement | Cases |
| --- | --- |
| B1 | 61, 82 |
| B2 | 73, 80 |
| B3 | 73 |
| B4 | 81 |
| O1 | 51, 59, 96, 116 |
| O2 | 96, 116 |
| O3 | 53, 58, 64, 65, 113 |
| O4 | 51, 53, 54, 61, 83, 113 |
| O5 | 53, 54, 58, 83 |
| O6 | 51, 55, 60, 83, 88 |
| O7 | 63, 64, 65, 69, 89 |
| O8 | 58, 113 |
| V1 | 20, 21, 33, 57, 94 |
| V2 | 15, 27, 31, 33 |
| V3 | 14, 19, 33 |
| V4 | 14, 18, 22, 23, 24, 25, 27, 33, 56 |
| V5 | 15, 16, 22, 23, 25, 31, 62, 94 |
| V6 | 14, 15, 16, 23, 32, 54 |
| V7 | 15, 16, 20, 25, 26, 30, 55, 85 |
| V8 | 21, 33 |
| V9 | 17, 34 |
| V10 | 18 |
| V11 | 33, 44 |
| M1 | 2, 8, 9 |
| M2 | 1, 2, 10, 11, 12, 93 |
| M3 | 2 |
| M4 | 1, 3, 4, 10, 12, 28 |
| M5 | 5, 6, 8, 10, 12, 31, 62 |
| M6 | 5, 7, 30, 85 |
| M7 | 5 |
| M8 | 11 |
| M9 | 12, 93, 114 |
| M10 | 10, 33 |
| G1 | 36, 38, 40, 115 |
| G2 | 36, 39, 72 |
| G3 | 41, 42, 43 |
| G4 | 37, 38, 44 |
| G5 | 38, 44, 115 |
| G6 | 51, 66, 72, 118 |
| G7 | 52, 70, 91, 118 |
| G8 | 36, 52, 70, 97 |
| G9 | 54, 115 |
| G10 | 115 |
| H1 | 63, 65, 67, 83, 86 |
| H2 | 67 |
| H3 | 67, 68, 84, 85 |
| H4 | 68, 90, 112 |
| H5 | 60, 63, 68, 74, 118 |
| H6 | 90 |
| H7 | 84, 111 |
| H8 | 95 |
| J1 | 71, 92 |
| J2 | 91 |
| J3 | 87 |
| J4 | 87 |
| J5 | 71, 87, 92 |
| I1 | 117 |
| I2 | 45 |
| I3 | 13, 35 |
| I4 | 117 |
| I5 | 27, 28, 29, 61, 62 |
| Y1 to Y8 | 110 to 119, 129 |
| XL1 to XL10 | 121, 122, 125 |
| 4.7, the exits of the wrapper | 51, 66, 71 |
| 8.5, the frozen tests | 120, 124, 126 |
| The tests that 015 asks of the writer for F6.8 | 27, 28, 29, 30 |
| 015 F7.1, F7.2, in this task’s part | 36, 38, 39 |

The three tests that the design review 2 of 015 (finding 2) asks of the writer for a drop of the middle belong to 123: this task drops nothing.
