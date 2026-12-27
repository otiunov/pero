# 015-contracts-log: test cases

Design pass 1, iteration 2. The statement numbers refer to `spec.md`, section 6; e1 to e7, g3, g4, E1 to E4 and C1 to C3 are the examples of its section 7.

Iteration 2 added the cases 67 and 68, of kind A, for the new statement F8, and one sentence to the expected result of case 62, of kind R, for the new text of X3. They stand in the sections “Files” and “Workspace”. No other case changed, and the numbers of the other cases are as they were.

Kinds:

- **A**: acceptance test, written in `tests/acceptance/tests/contracts_step_log/` from the specification.
- **U**: unit test next to the code, in `crates/pero-contracts/src/step_log/`, **written by the developer**. There are four: cases 57, 58, 59 and 60, in the section “Unit tests” below. Case 61 checks that they exist.
- **C**: a command that the integration tester runs in the task worktree; it changes no tracked file.
- **R**: checked by the code reviewer by reading; no automated test. The reviewer reads the local diff between main and the task branch, `git diff main...HEAD` in the task worktree, and the files of that worktree. There is no pull request at that step.

Every expected value below was checked against a throwaway implementation of the interface.

Conventions for the tests:

- All names come from `pero_contracts::step_log`; `Timestamp`, `FormatVersion` and `FormatVersionError` come from the crate root.
- A text in double quotes is a Rust string literal and `b"…"` is a Rust byte string literal, with their escapes: `\n` is a line feed, `\r` a carriage return, `\t` a tab, `\0` a NUL byte, `\xff` the byte `FF`, `\u{1b}` the character U+001B. “16384 × `a`” is the letter repeated that many times.
- `ts("…")` stands for `"…".parse::<Timestamp>().unwrap()` and `pos(n)` for `LogPosition::new(n)`.
- `line(at, stream, continued, text)` stands for `LogEntry::Line(LogLine { at: ts(at), stream, continued, text: text.to_string() })`, and `gap(at, bytes, lines)` for `LogEntry::Gap(LogGap { at: ts(at), bytes, lines })`.
- “The bytes of an entry” are what `encode` appends to an empty `Vec`. “The line of e1” is the text in the third column of the table of section 7, without a line feed; the line of e6 ends with a space.
- E1 to E4 are the files of section 7 as bytes: every line with its line feed and nothing else. Their lengths are 142, 225, 222 and 211 bytes; a test checks the length of each, so that a lost space at the end of the line of e6 is noticed.
- “`P`” is the prefix `"2026-12-10T03:00:02.500Z out "`, 29 bytes, and “`N`” is `"2026-12-10T03:07:40.000Z gap "`, 29 bytes.
- `read_after(file, after)` is the procedure of section 5.9 of the specification, written as a function of the test: it returns the list of pairs of a position and an entry, and the position to continue from. In the expected results a pair is written as `45: e2`.
- “C1 with `member` set to …” and “C1 without `member`” mean: read the text of the example as a `serde_json::Value`, set or remove the member, write it with `serde_json::to_string`, and read the result as a `LogEntry`. Where a row says “in the text”, the change is made in the text itself, because a `Value` cannot hold it.
- Errors are compared with `==`: all four error enums have `PartialEq`.
- The tests need no async runtime, no clock and no files.

## Skeleton

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 1 | The crate is built | A test file imports from `pero_contracts::step_log`: `LOG_FORMAT`, `LINE_PREFIX_LEN`, `MAX_TEXT_LEN`, `MAX_LINE_LEN`, `MAX_HEADER_LEN`, `MAX_GAP_LEN`, `LogStream`, `LogPosition`, `LogPositionError`, `LogLine`, `LogGap`, `LogEntry`, `encode_line`, `LogEncodeError`, `LogDecodeError`, `LogHeader`, `LogHeaderError`, `LogMap`; and reads the six constants | It compiles. `LOG_FORMAT == FormatVersion::V1`; the lengths are 29, 16384, 16413, 36 and 83; `MAX_LINE_LEN == LINE_PREFIX_LEN + MAX_TEXT_LEN` | Sections 4 and 5.2 | A |
| 2 | The local diff between main and the task branch | Read `src/step_log/mod.rs` and the files next to it | Every public name of section 5 is reachable as `pero_contracts::step_log::<Name>`; submodules are private; the crate root re-exports nothing of `step_log`; the module uses nothing of `workflow`, `state` or `api` | Section 4 | R |

## Stream

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 3 | `LogStream::Out` and `LogStream::Err` | For each: `as_str()`; `to_string()`; `serde_json::to_string`; `serde_json::from_str::<LogStream>` of the text in double quotes | `out` and `err`; the same; `"out"` and `"err"` with the quotes; the stream itself | S1 | A |
| 4 | None | Read as `LogStream` each of the JSON texts `"Out"`, `"OUT"`, `"stdout"`, `"output"`, `"error"`, `"gap"`, `""`, `0`, `true`, `null`, `["out"]` | An error every time | S2 | A |

## Position

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 5 | None | `LogPosition::START.get()`; `LogPosition::default() == LogPosition::START`; `pos(131).get()`; `pos(u64::MAX).get()`; `pos(0) < pos(1)`, `pos(9) < pos(10)`, `pos(131) < pos(u64::MAX)`; `to_string()` of `pos(0)`, `pos(131)`, `pos(u64::MAX)` | 0; true; 131; `u64::MAX`; true three times; `0`, `131`, `18446744073709551615` | P1, P2 | A |
| 6 | None | `parse::<LogPosition>()` of `"0"`, `"7"`, `"131"`, `"10000000000000000000"`, `"18446744073709551615"`; `to_string()` of each result | `Ok` with the positions 0, 7, 131, 10000000000000000000 and `u64::MAX`; the text that was parsed | P3 | A |
| 7 | None | `parse::<LogPosition>()` of each of `""`, `"00"`, `"01"`, `"0131"`, `"+1"`, `"-1"`, `"-0"`, `" 1"`, `"1 "`, `"1.0"`, `"1e3"`, `"0x10"`, `"1_000"`, `"18446744073709551616"`, `"99999999999999999999"`, `"100000000000000000000"`, `"\u{ff11}"` (a full-width digit one), `"abc"`, `"1\n"`. Then print the error for `"x"` | `Err(LogPositionError::Malformed { value })` with `value` equal to the input, every time. The text `log position "x" is malformed: expected a whole number from 0 to 18446744073709551615, without sign and without leading zeros` | P4 | A |
| 8 | None | `serde_json::to_string` of `pos(131)` and of `LogPosition::START`; read as `LogPosition` the JSON texts `"131"` and `"18446744073709551615"`; read each of the JSON texts `131`, `0`, `"01"`, `"-1"`, `""`, `"1.0"`, `null`, `true`, `[]`, `{}`, `["1"]`; print the error for `"01"` | `"131"` and `"0"`, with the quotes; `pos(131)` and `pos(u64::MAX)`; an error every time; a text that contains `log position "01" is malformed` | P5 | A |

## Writing an entry

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 9 | An empty `Vec` for each call | `encode_line` with the members of e1, of e2 and of e3 | `Ok(())` each time. The `Vec` holds the line of the entry and one line feed: 45, 52 and 34 bytes. For e1 the length equals `LINE_PREFIX_LEN + "fetching page 1".len() + 1` | W1 | A |
| 10 | An empty `Vec` for each call; the time `ts("2026-12-10T03:00:04.250Z")` | `encode_line` with `Out`, `true`, `" (retry)"`; with `Err`, `true`, `"x"`; with `Err`, `false`, `"x"` | `"2026-12-10T03:00:04.250Z out+ (retry)\n"`, 38 bytes; `"2026-12-10T03:00:04.250Z err+x\n"`; `"2026-12-10T03:00:04.250Z err x\n"` | W1 | A |
| 11 | An empty `Vec`; a second `Vec` that holds the four bytes `kept` | Into the first: `LogHeader::default().encode`, then `encode_line` with the members of e1, e2 and e3 in turn. Into the second: `encode_line` with the members of e3 | The first holds the bytes of E1, 142 bytes. The second holds `"kept2026-12-10T03:00:03.004Z out done\n"` | W1, F1 | A |
| 12 | An empty `Vec` for each call; the time `ts("2026-12-10T03:00:05Z")` | `encode_line` with `Err`, `false`, `""`. Then, with `Out` and `false`, for each of the texts `"a\rb"`, `"ends with a carriage return\r"`, `"\ttab"`, `"nul\0nul"`, `"\u{1b}[31mred\u{1b}[0m"`, `"  two spaces before and after  "`, `"é"`, `"日本語"`, `"line\u{2028}separator"`, `"\u{85}"`, `"2026-12-10T03:00:05.000Z out nested"`, `"+"`, 16384 × `a`, and 4096 × `🦀`, which is 16384 bytes | The first gives `"2026-12-10T03:00:05.000Z err \n"`, 30 bytes. Every other call gives `Ok(())`, and the `Vec` holds `"2026-12-10T03:00:05.000Z out "`, then exactly the bytes of the text, then one line feed: `29 + text.len() + 1` bytes. For 16384 × `a` that is 16414 bytes, `MAX_LINE_LEN + 1` | W2 | A |
| 13 | A `Vec` that holds `kept`, for each call; the time `ts("2026-12-10T03:00:05Z")`, the stream `Out` | For each text of the table “Case 13” below, with `continued` false and with `continued` true: `encode_line`; and `LogEntry::Line(LogLine { .. }).encode` with the same members | The error of the table, from both functions and for both values of `continued`. The `Vec` still holds exactly `kept` | W3, W5 | A |
| 14 | An empty `Vec` for each call | `encode_line` with `Out`, `false`, `"x"` and the time `Timestamp::UNIX_EPOCH`; `Timestamp::MAX`; `ts("2026-12-25T03:00:00Z")`; `ts("2026-12-25T03:00:00.007Z")` | `"1970-01-01T00:00:00.000Z out x\n"`; `"9998-12-31T23:59:59.999Z out x\n"`; `"2026-12-25T03:00:00.000Z out x\n"`; `"2026-12-25T03:00:00.007Z out x\n"` | W4 | A |
| 15 | e1 to e7, g3, g4, and the notes named in the action | For e1 to e7: the bytes of the entry, and what `encode_line` writes for its members. The bytes of g3 and of g4; of `gap("2026-12-10T03:07:40Z", 1, 1)`; of `gap("2026-12-10T03:07:40Z", 1048576, 20000)`; of `gap("2026-12-10T03:07:40Z", u64::MAX, u64::MAX)`. Then `g3.encode` into a `Vec` that holds `kept` | For e1 to e7 the two are equal, with the lengths 45, 52, 34, 45, 38, 30, 33. The line of g3 and a line feed, 46 bytes; the line of g4 and a line feed, 47 bytes; `"2026-12-10T03:07:40.000Z gap bytes=1 lines=1\n"`, 45 bytes; `"2026-12-10T03:07:40.000Z gap bytes=1048576 lines=20000\n"`; `"2026-12-10T03:07:40.000Z gap bytes=18446744073709551615 lines=18446744073709551615\n"`, 83 bytes, which is `MAX_GAP_LEN`. The last `Vec` holds `kept` followed by the line of g3 and a line feed | W5, W6 | A |
| 16 | A `Vec` that holds `kept`, for each call | `encode` of `gap("2026-12-10T03:07:40Z", 0, 3)`, of `gap("2026-12-10T03:07:40Z", 3, 0)` and of `gap("2026-12-10T03:07:40Z", 0, 0)` | `Err(LogEncodeError::EmptyGap { bytes, lines })` with the two numbers of the note; the `Vec` still holds exactly `kept` | W7 | A |
| 17 | None | `to_string()` of `LogEncodeError::TextTooLong { len: 16385 }`, of `LogEncodeError::LineFeed { index: 1 }` and of `LogEncodeError::EmptyGap { bytes: 0, lines: 3 }` | `the text of a log line has 16385 bytes, more than the 16384 that one entry holds`; `the text of a log line holds a line feed at byte 1`; `a gap note for 0 bytes in 3 lines is not valid: both numbers are at least 1` | W8 | A |

Case 13:

| Text | Error |
| --- | --- |
| 16385 × `a` | `LogEncodeError::TextTooLong { len: 16385 }` |
| 4096 × `🦀` followed by `a` | `LogEncodeError::TextTooLong { len: 16385 }` |
| `"a\nb"` | `LogEncodeError::LineFeed { index: 1 }` |
| `"\n"` | `LogEncodeError::LineFeed { index: 0 }` |
| `"ends\n"` | `LogEncodeError::LineFeed { index: 4 }` |
| `"é\nb\nc"` | `LogEncodeError::LineFeed { index: 2 }` |
| `"a\r\nb"` | `LogEncodeError::LineFeed { index: 2 }` |
| `"\n"` followed by 16385 × `a` | `LogEncodeError::TextTooLong { len: 16386 }` |

## Reading an entry

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 18 | None | `LogEntry::decode` of the line of e1, of e2, of e5 and of e6; of `"2026-12-10T03:00:05.000Z err+"`; of the line of g3 and of g4 | `Ok(e1)`, `Ok(e2)`, `Ok(e5)`, `Ok(e6)`; `Ok(line("2026-12-10T03:00:05Z", Err, true, ""))`; `Ok(g3)`, `Ok(g4)` | R1, R5 | A |
| 19 | The entries e1 to e7, g3, g4, `gap("1970-01-01T00:00:00Z", 1, 1)`, `gap("9998-12-31T23:59:59.999Z", u64::MAX, u64::MAX)`, `line("1970-01-01T00:00:00Z", Out, false, "")`, `line("9998-12-31T23:59:59.999Z", Err, true, t)` with `t` 16384 × `a`, `line("2026-12-10T03:00:05Z", Out, false, "a\rb\t\0é日本語🦀 ")`, `line("2026-12-10T03:00:05Z", Out, false, "2026-12-10T03:00:05.000Z gap bytes=1 lines=1")`. And the files E1 to E4 | For each entry: take its bytes, look at them, and `decode` them without the last byte. For each line of E1 to E4 after the header: `decode` it, and take the bytes of the result | The bytes end with a line feed, hold no other line feed and are at most `MAX_LINE_LEN + 1` long; `decode` gives the entry back. For each line of the files, the bytes of the result are that line and a line feed | R1, R2 | A |
| 20 | None | For each of the texts `""`, `" "`, `"  x  "`, `"x\r"`, `"\tx"`, `"+"`, `" +x"`, `"out "`, `"é"`, `"\u{feff}x"`, `"2026-12-10T03:00:02.500Z err nested"`, `"bytes=1 lines=1"`: `decode` of `P` followed by the text | `Ok(line("2026-12-10T03:00:02.500Z", Out, false, text))` with exactly that text | R5 | A |
| 21 | None | `decode` of `P` followed by 16384 × `a`, which is 16413 bytes; of `P` followed by 16385 × `a`; of 100000 × `z` | `Ok` with the line whose text is 16384 × `a`; `Err(LogDecodeError::TooLong { len: 16414 })`; `Err(LogDecodeError::TooLong { len: 100000 })` | R3 | A |
| 22 | None | `decode` of `b"2026-12-10T03:00:03.004Z out done\n"`; of `b"2026-12-10T03:00:03.004Z out do\nne"`; of `b"\n"`; of `b"a\nb\nc"` | `Err(LogDecodeError::LineFeed { index })` with `index` 33, 31, 0 and 1 | R3 | A |
| 23 | None | `decode` of `b"2026-12-10T03:00:03.004Z out ab\xff"`; of `b"2026-12-10T03:00:03.004Z out \xc3"`; of `b"\xff2026-12-10T03:00:03.004Z out done"`; of `b"2026-12-10T03:00:03.004Z out \xed\xa0\x80"` | `Err(LogDecodeError::NotUtf8 { valid_up_to })` with `valid_up_to` 31, 29, 0 and 29 | R3 | A |
| 24 | None | `decode` of each line of the table “Case 24” below | `Err(LogDecodeError::Prefix { start })` with the `start` of the table, which never has more than 29 characters | R4 | A |
| 25 | None | `decode` of 16414 bytes that are all `z`, but for a line feed at index 5 and the byte `FF` at index 9; of `b"\xff\n"`; of `b"zz\xff"`; of `b"2026-12-10T03:00:02.500Z gap \xff"`; of `"2026-12-10T03:00:02.500Z gup bytes=x"` | `Err(TooLong { len: 16414 })`; `Err(LineFeed { index: 1 })`; `Err(NotUtf8 { valid_up_to: 2 })`; `Err(NotUtf8 { valid_up_to: 29 })`; `Err(Prefix { start })` with `start` equal to `"2026-12-10T03:00:02.500Z gup "` | R3 | A |
| 26 | None | `decode` of `N` followed by `"bytes=86 lines=2"`; by `"bytes=1 lines=1"`; by `"bytes=1048576 lines=20000"`; by `"bytes=10 lines=10000000000000000000"`; by `"bytes=18446744073709551615 lines=18446744073709551615"` | `Ok(gap("2026-12-10T03:07:40Z", b, l))` with `b` and `l` equal to 86 and 2; 1 and 1; 1048576 and 20000; 10 and 10000000000000000000; `u64::MAX` and `u64::MAX` | R6 | A |
| 27 | None | `decode` of `N` followed by each text of the list “Case 27” below; by 100 × `z`; by 100 × `é` | `Err(LogDecodeError::Gap { text })`: for a text of the list, `text` equals it; for the last two it is 64 × `z` and 64 × `é` | R6 | A |
| 28 | None | `to_string()` of `LogDecodeError::TooLong { len: 16414 }`, of `LogDecodeError::LineFeed { index: 33 }`, of `LogDecodeError::NotUtf8 { valid_up_to: 31 }`; of the error that `decode` gives for `"2026-12-10T03:00:02Z out hello there"`; of the error for `N` followed by `"bytes=0 lines=1"` | `a log line has 16414 bytes, more than the 16413 of the longest entry`; `a log line holds a line feed at byte 33`; `a log line is not valid UTF-8 from byte 31 on`; `a log line starts with "2026-12-10T03:00:02Z out hell", which is not a timestamp with milliseconds, a space, one of out, err and gap, and a space or a plus sign`; `the gap note "bytes=0 lines=1" is malformed: expected the form bytes=1048576 lines=20000, with both numbers at least 1` | R7 | A |

Case 24:

| Line | `start` | Why |
| --- | --- | --- |
| `""` | `""` | Empty |
| `"x"` | `"x"` | Too short |
| `"2026-12-10T03:00:02.500Z out"` | `"2026-12-10T03:00:02.500Z out"` | 28 bytes: the separator is missing |
| `"2026-12-10T03:00:02.500Z"` | `"2026-12-10T03:00:02.500Z"` | The time alone |
| `"2026-12-10T03:00:02Z out hello there"` | `"2026-12-10T03:00:02Z out hell"` | No milliseconds |
| `"2026-12-10t03:00:02.500Z out x"` | `"2026-12-10t03:00:02.500Z out "` | Lower-case `t` |
| `"2026-12-10T03:00:02.500z out x"` | `"2026-12-10T03:00:02.500z out "` | Lower-case `z` |
| `"2026-12-10 03:00:02.500Z out x"` | `"2026-12-10 03:00:02.500Z out "` | A space in place of `T` |
| `"2026-12-10T03:00:02,500Z out x"` | `"2026-12-10T03:00:02,500Z out "` | A comma |
| `"2026-12-10T03:00:02+00:00 out x"` | `"2026-12-10T03:00:02+00:00 out"` | An offset |
| `"2026-13-10T03:00:02.500Z out x"` | `"2026-13-10T03:00:02.500Z out "` | Month 13 |
| `"2026-02-30T03:00:02.500Z out x"` | `"2026-02-30T03:00:02.500Z out "` | 30 February |
| `"2026-12-10T24:00:00.000Z out x"` | `"2026-12-10T24:00:00.000Z out "` | Hour 24 |
| `"2026-12-31T23:59:60.000Z out x"` | `"2026-12-31T23:59:60.000Z out "` | Second 60 |
| `"1969-12-31T23:59:59.999Z out x"` | `"1969-12-31T23:59:59.999Z out "` | Before the range of `Timestamp` |
| `"9999-01-01T00:00:00.000Z out x"` | `"9999-01-01T00:00:00.000Z out "` | After the range of `Timestamp` |
| `"\u{ff12}026-12-10T03:00:02.500Z out x"` | `"\u{ff12}026-12-10T03:00:02.500Z out "` | A full-width digit two; 29 characters, 31 bytes |
| `"2026-12-10T03:00:02.500Z-out x"` | `"2026-12-10T03:00:02.500Z-out "` | No space after the time |
| `"2026-12-10T03:00:02.500Z  out x"` | `"2026-12-10T03:00:02.500Z  out"` | Two spaces |
| `"2026-12-10T03:00:02.500Z OUT x"` | `"2026-12-10T03:00:02.500Z OUT "` | Upper case |
| `"2026-12-10T03:00:02.500Z log x"` | `"2026-12-10T03:00:02.500Z log "` | An unknown marker |
| `"2026-12-10T03:00:02.500Z stdout x"` | `"2026-12-10T03:00:02.500Z stdo"` | A long marker |
| `"2026-12-10T03:00:02.500Z out-x"` | `"2026-12-10T03:00:02.500Z out-"` | A wrong separator |
| `"2026-12-10T03:00:02.500Z outx"` | `"2026-12-10T03:00:02.500Z outx"` | No separator |
| `"2026-12-10T03:00:02.500Z out\tx"` | `"2026-12-10T03:00:02.500Z out\t"` | A tab as the separator |
| `"2026-12-10T03:00:02.500Z gap+bytes=1 lines=1"` | `"2026-12-10T03:00:02.500Z gap+"` | `+` after `gap` |
| `"2026-12-10T03:00:02.500Z éut x"` | `"2026-12-10T03:00:02.500Z éut "` | A marker outside ASCII |
| `"2026-12-10T03:00:02.500Z outé"` | `"2026-12-10T03:00:02.500Z outé"` | A separator outside ASCII |
| `"pero-log 1"` | `"pero-log 1"` | A header |
| `"pero-log 1 gap=45"` | `"pero-log 1 gap=45"` | A header |
| 40 × `é` | 29 × `é` | 29 characters, not 29 bytes |

Case 27, each text on its own: `""`, `"bytes=0 lines=1"`, `"bytes=1 lines=0"`, `"bytes=0 lines=0"`, `"bytes=01 lines=1"`, `"bytes=1 lines=01"`, `"bytes=+1 lines=1"`, `"bytes=-1 lines=1"`, `"bytes=1.0 lines=1"`, `"bytes=1  lines=1"` (two spaces), `"bytes=1 lines=1 "`, `" bytes=1 lines=1"`, `"bytes=1 lines=1\r"`, `"bytes=1,lines=1"`, `"bytes=1\tlines=1"`, `"lines=1 bytes=1"`, `"bytes=1"`, `"bytes=1 lines="`, `"bytes= lines=1"`, `"bytes=1 lines=1 lines=1"`, `"Bytes=1 lines=1"`, `"bytes=1 lines=1x"`, `"bytes=x lines=1"`, `"bytes=18446744073709551616 lines=1"`, `"bytes=1 lines=18446744073709551616"`, `"bytes=\u{ff11} lines=1"` (a full-width digit one), `"5000 bytes in 100 lines"`.

## Header

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 29 | An empty `Vec` for each call; a last `Vec` that holds `kept` | `LogHeader::default() == LogHeader { gap_at: None }`. `encode` of `LogHeader::default()`; of the headers with `gap_at` equal to `Some(pos(45))`, `Some(pos(0))` and `Some(pos(u64::MAX))`. Into the last `Vec`: `encode` of the header with `Some(pos(45))` | True. `"pero-log 1\n"`; `"pero-log 1 gap=45\n"`; `"pero-log 1 gap=0\n"`; `"pero-log 1 gap=18446744073709551615\n"`, which is `MAX_HEADER_LEN` bytes. `"keptpero-log 1 gap=45\n"` | H1 | A |
| 30 | None | `LogHeader::decode` of `b"pero-log 1\n"`; of `b"pero-log 1 gap=45\n"`; of `b"pero-log 1 gap=0\n"`; of `b"pero-log 1 gap=18446744073709551615\n"`. Of each of E1 to E4, whole, and of its first `MAX_HEADER_LEN` bytes. Of `b"pero-log 1\n\xff\xfe not a log line \n\n"`; of `b"pero-log 1\npero-log 2\n"`. For each of the headers with `gap_at` equal to `None`, `Some(pos(0))`, `Some(pos(7))`, `Some(pos(26214400))` and `Some(pos(u64::MAX))`: `decode` of what `encode` wrote | `Ok` with the header without a note and 11; with `Some(pos(45))` and 18; with `Some(pos(0))` and 17; with `Some(pos(u64::MAX))` and 36. For E1 and E2: no note and 11, both times; for E3 and E4: `Some(pos(45))` and 18, both times. No note and 11, twice. The header that was encoded and the number of bytes written | H2 | A |
| 31 | None | `decode` of `b"pero-log 2\n"`; of `b"pero-log 2 gap=45\n"`; of `b"pero-log 2 anything at all"`; of `b"pero-log 3 \xff\xff"`; of `b"pero-log 10\n"`; of `b"pero-log 4294967295\n"` | `Err(LogHeaderError::Unsupported { source: FormatVersionError::Unsupported { found, newest: 1 } })` with `found` 2, 2, 2, 3, 10 and 4294967295 | H3 | A |
| 32 | None | `decode` of each input of the list “Case 32” below | `Err(LogHeaderError::Malformed { .. })` every time | H3, H4 | A |
| 33 | None | `decode` of `b""`; of `b"hello world\nmore"`; of `b"pero-log 1 gap=01\nrest"`; of `b"pero-log 1"`; of 100 × `a`; of `b"2026-12-10T03:00:02.500Z out fetching page 1\n"`; of `b"\nx"` | `Err(LogHeaderError::Malformed { start })` with `start` equal to `""`; `"hello world"`; `"pero-log 1 gap=01"`; `"pero-log 1"`; 36 × `a`; `"2026-12-10T03:00:02.500Z out fetchin"`; `""` | H5 | A |
| 34 | The errors that `decode` gives for `b"pero-log 2\n"` and for `b"hello world\nmore"` | For each: `to_string()` and `std::error::Error::source` | For the first: `the step log has a format that this version of Pero does not read`, and a source that prints as `format version 2 is newer than this version of Pero reads (up to 1)`. For the second: `a step log starts with "hello world", which is not a header such as pero-log 1 or pero-log 1 gap=45`, and no source | H6 | A |

Case 32, each input on its own: `b""`, `b"\n"`, `b"pero-log"`, `b"pero-log "`, `b"pero-log \n"`, `b"pero-log 1"`, `b"pero-log 2"`, `b"pero-log 1 "`, `b"pero-log 1 \n"`, `b"pero-log 1 gap=\n"`, `b"pero-log 1 gap=45"`, `b"pero-log 1 gap=01\n"`, `b"pero-log 1 gap=45 \n"`, `b"pero-log 1 gap=-1\n"`, `b"pero-log 1 gap=18446744073709551616\n"`, `b"pero-log 1 cut=45\n"`, `b"pero-log 1  gap=45\n"` (two spaces), `b"pero-log 1 gap=45 gap=45\n"`, `b"pero-log 1 GAP=45\n"`, `b"pero-log 0\n"`, `b"pero-log 01\n"`, `b"pero-log 4294967296\n"`, `b"pero-log -1\n"`, `b"pero-log +1\n"`, `b"pero-log one\n"`, `b"Pero-log 1\n"`, `b"pero-log  1\n"` (two spaces), `b"pero-log1\n"`, `b"pero-log 1\r\n"`, `b" pero-log 1\n"`, `b"\xef\xbb\xbfpero-log 1\n"`, `b"pero-log 1x\n"`, `b"2026-12-10T03:00:02.500Z out fetching page 1\n"`.

## Map

In this section “the note of g3” is the `LogGap` inside g3, and a pair `45 → 63` means that the function gives 63 for 45.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 35 | `LogMap::without_gap(11)` | `offset_of(pos(p))` for `p` in 0, 1, 45, 97, 131, 1000, and `position_of` of each result; `position_of(o)` for `o` in 0, 1, 10, 11. Then `LogMap::without_gap(0)`: `offset_of(pos(5))` and `position_of(5)` | 11, 12, 56, 108, 142, 1011, and the position `p` back each time; `LogPosition::START` four times. 5 and `pos(5)` | M1 | A |
| 36 | `LogMap::with_gap(18, pos(45), &note)` with the note of g3; this is the map of E3 | `offset_of(pos(p))` for the pairs `0 → 18`, `1 → 19`, `44 → 62`, `45 → 63`, `46 → 63`, `97 → 63`, `130 → 63`, `131 → 109`, `132 → 110`, `176 → 154`, `214 → 192`, `244 → 222`, `245 → 223`. `position_of(o)` for the pairs `0 → 0`, `17 → 0`, `18 → 0`, `19 → 1`, `62 → 44`, `63 → 45`, `64 → 45`, `108 → 45`, `109 → 131`, `110 → 132`, `154 → 176`, `192 → 214`, `222 → 244`, `223 → 245` | The second number of each pair, as an offset or as `pos(..)` | M2 | A |
| 37 | The maps named in the action | With `LogMap::with_gap(18, pos(45), &note)` and the note of g4, the map of E4: `offset_of` for `45 → 63`, `175 → 63`, `176 → 110`, `214 → 148`, `244 → 178`, `277 → 211`; `position_of` for `63 → 45`, `109 → 45`, `110 → 176`, `148 → 214`, `178 → 244`, `211 → 277`. With `with_gap(18, pos(45), &note)` and the note of `gap("2026-12-10T03:07:40Z", 1, 1)`: `offset_of(pos(46))`, `position_of(107)`, `position_of(108)`. With `with_gap(17, pos(0), &note)` and the note of `gap("2026-12-10T03:07:40Z", 5000, 100)`: `offset_of` of `pos(0)`, `pos(4999)` and `pos(5000)`; `position_of` of 17 and of 67. Compare `with_gap(18, pos(45), &note)` built with the note of `gap("1970-01-01T00:00:00Z", 86, 2)` and with the note of g3; compare `without_gap(18)` with the latter | The second number of each pair. 108; `pos(45)`; `pos(46)`. 17, 17 and 67; `pos(0)` and `pos(5000)`. The two maps with a note are equal; the map without a note is not equal to them | M2, M3 | A |
| 38 | The maps named in the action | With `without_gap(11)`: `offset_of` of `pos(u64::MAX - 11)`, `pos(u64::MAX - 10)` and `pos(u64::MAX)`; `position_of(u64::MAX)`. `without_gap(usize::MAX).position_of(5)`. With the map of case 36: `offset_of(pos(u64::MAX))`; `position_of` of `u64::MAX`, `u64::MAX - 22` and `u64::MAX - 23`. With `with_gap(18, pos(u64::MAX), &note)` and the note of `gap("2026-12-10T03:07:40Z", u64::MAX, u64::MAX)`: `offset_of` of `pos(0)` and `pos(u64::MAX)`; `position_of` of `u64::MAX` and of 0 | `u64::MAX` three times; `pos(u64::MAX - 11)`. `LogPosition::START`. `u64::MAX - 22`; `pos(u64::MAX)`, `pos(u64::MAX)`, `pos(u64::MAX - 1)`. 18 and `u64::MAX`; `pos(u64::MAX - 18)` and `LogPosition::START` | M4 | A |
| 39 | The map of case 36, and `without_gap(11)` | With the first: `position_of(offset_of(pos(p)))` for every `p` from 0 to 400; `offset_of(position_of(o))` for every `o` from 18 to 400; and for every `v` from 0 to 399 compare `offset_of(pos(v))` with `offset_of(pos(v + 1))` and `position_of(v)` with `position_of(v + 1)`. With the second: `position_of(offset_of(pos(p)))` for every `p` from 0 to 400 | `pos(p)` for `p ≤ 45` and for `p ≥ 131`, and `pos(45)` for the others; `o` for `o ≤ 63` and for `o ≥ 109`, and 63 for the others; the first of each two is never above the second. `pos(p)` every time | M5 | A |

## Files

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 40 | An empty `Vec` for each file | Build four files: the header without a note, then e1, e2, e3; the same header, then e1 to e5; the header with `Some(pos(45))`, then e1, g3, e4, e5, e6; the same header, then e1, g4, e5, e6, e7. Each with `LogHeader::encode` and `LogEntry::encode`. Then, for each of E1 to E4, `decode` every line after the header | The bytes of E1, E2, E3 and E4, with the lengths 142, 225, 222 and 211. The decoded entries are e1, e2, e3; e1 to e5; e1, g3, e4, e5, e6; e1, g4, e5, e6, e7 | F1 | A |
| 41 | E1 | `read_after(E1, pos(0))`, `pos(45)`, `pos(97)`, `pos(131)`. Then E1 followed by the first 1, the first 29 and the first 44 bytes of the bytes of e4, three files: for each, `read_after` with `pos(97)` and with `pos(131)`. Then E1 followed by all 45 bytes of e4: `read_after` with `pos(131)`. Then `read_after(b"pero-log 1\n", pos(0))` | `0: e1, 45: e2, 97: e3` and `pos(131)`; `45: e2, 97: e3` and `pos(131)`; `97: e3` and `pos(131)`; nothing and `pos(131)`. For the three files: `97: e3` and `pos(131)`; nothing and `pos(131)`. `131: e4` and `pos(176)`. Nothing and `pos(0)` | F2, F3, F4 | A |
| 42 | E2 and E3 | `read_after(E2, pos(131))` and `read_after(E2, pos(214))`. `read_after(E3, ..)` with `pos(0)`; with `pos(45)` and with `pos(97)`; with `pos(131)`; with `pos(214)`; with `pos(244)` | `131: e4, 176: e5` and `pos(214)`; nothing and `pos(214)`. `0: e1, 45: g3, 131: e4, 176: e5, 214: e6` and `pos(244)`; `45: g3, 131: e4, 176: e5, 214: e6` and `pos(244)`, twice; `131: e4, 176: e5, 214: e6` and `pos(244)`; `214: e6` and `pos(244)`; nothing and `pos(244)` | F2, F3 | A |
| 43 | E4, and two files built with `encode`: the header with `Some(pos(45))`, then e1 and g4; the header with `Some(pos(0))`, then `gap("2026-12-10T03:00:06.100Z", 176, 4)` and e5 | `read_after(E4, ..)` with `pos(0)`; with `pos(45)`, `pos(97)` and `pos(131)`; with `pos(176)`; with `pos(244)`; with `pos(277)`. The second file with `pos(0)` and with `pos(176)`. The third file with `pos(0)` | `0: e1, 45: g4, 176: e5, 214: e6, 244: e7` and `pos(277)`; `45: g4, 176: e5, 214: e6, 244: e7` and `pos(277)`, three times; `176: e5, 214: e6, 244: e7` and `pos(277)`; `244: e7` and `pos(277)`; nothing and `pos(277)`. `0: e1, 45: g4` and `pos(176)`; nothing and `pos(176)`. `0:` that note, `176: e5`, and `pos(214)` | F3 | A |
| 44 | E1 to E4 | `read_after(file, LogPosition::START)` for each of the four files. Collect, over the four results, the position of each of e1 to e7 wherever it occurs, and the position of each note | Every one of e1 to e7 has the same position in every file that holds it: 0, 45, 97, 131, 176, 214, 244. Both notes have the position 45. The positions to continue from are 131, 214, 244 and 277 | F5 | A |
| 67 | Six versions of one log, in the order of time: `E0`, the 11 bytes `b"pero-log 1\n"`; E1; `E1f`, which is E1 followed by the first 29 bytes of the bytes of e4; E2; E3; E4. Five followers, each with a list of these versions | Each follower starts with `pos(0)` and calls `read_after` on the versions of its list in turn, each time with the position that the call before returned. Follower 1: `E0`, E1, `E1f`, E2, E3, E4, and E4 once more. Follower 2: E1, E4. Follower 3: E2, E4. Follower 4: E1, E3, E4. Follower 5: E3, E4. For each follower, collect the lines of output of all its answers, in order | Follower 1: nothing and `pos(0)`; `0: e1, 45: e2, 97: e3` and `pos(131)`; nothing and `pos(131)`; `131: e4, 176: e5` and `pos(214)`; `214: e6` and `pos(244)`; `244: e7` and `pos(277)`; nothing and `pos(277)`. Its lines are e1 to e7, and it gets no note. Follower 2: `0: e1, 45: e2, 97: e3` and `pos(131)`; `45: g4, 176: e5, 214: e6, 244: e7` and `pos(277)`. Its lines are e1, e2, e3, e5, e6, e7; the note has a position below the 131 that was sent. Follower 3: `0: e1, 45: e2, 97: e3, 131: e4, 176: e5` and `pos(214)`; `214: e6, 244: e7` and `pos(277)`. Its lines are e1 to e7, and it gets no note. Follower 4: `0: e1, 45: e2, 97: e3` and `pos(131)`; `131: e4, 176: e5, 214: e6` and `pos(244)`; `244: e7` and `pos(277)`. Its lines are e1 to e7, and it gets no note. Follower 5: `0: e1, 45: g3, 131: e4, 176: e5, 214: e6` and `pos(244)`; `244: e7` and `pos(277)`. Its lines are e1, e4, e5, e6, e7. For every follower: no call returns a position below the one it was given, and no line of output is in two answers | F8.3 | A |
| 68 | E1 to E4, in this order | For every pair of an earlier file and a later one, a file paired with itself included, which is ten pairs: take every position that `read_after(earlier, pos(0))` returns, with an entry or as the position to continue from, and call `read_after(later, p)` with each such `p` | In every call the offset at which reading starts, step 3 of section 5.9, is not beyond the end of the later file and is the length of its header or directly follows a line feed. Every call returns, as the position to continue from, the end of the later file: 131, 214, 244 or 277. Every line of output in its answer has a position at or above `p`, and a note in its answer has the position 45 | F8.2 | A |

## JSON

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 45 | e1, e5, g3; `line("2026-12-10T03:00:05Z", Err, false, "a\"b\\c\td\0é")`; `gap("2026-12-10T03:00:05Z", u64::MAX, u64::MAX)` | Write each as JSON, and read each written text as a `LogEntry`. Read C1, C2 and C3 | The texts of C1, C2 and C3 for the first three. For the fourth, the text in which the member `text` is written as `"a\"b\\c\td\u0000é"`, that is: `{"kind":"line","at":"2026-12-10T03:00:05.000Z","stream":"err","continued":false,"text":"a\"b\\c\td\u0000é"}`. For the fifth: `{"kind":"gap","at":"2026-12-10T03:00:05.000Z","bytes":18446744073709551615,"lines":18446744073709551615}`. Every text reads back as the entry it was written from; C1, C2 and C3 read as e1, e5 and g3 | J1 | A |
| 46 | None | Read as `LogEntry`: the object with the members in the order `text`, `continued`, `kind`, `stream`, `at` and the values of C1, with spaces and line feeds between all tokens; `{"lines":2,"bytes":86,"at":"2026-12-10T03:00:05.100Z","kind":"gap"}`; `{"kind":"line","at":"2026-12-10T03:00:05Z","stream":"err","continued":false,"text":""}` | e1; g3; e6 | J2 | A |
| 47 | C1 and C3 | Read as `LogEntry` each text of the list “Case 47” below | An error every time | J3 | A |
| 48 | None | Read `{"kind":"line","at":"2026-12-10T03:00:05Z","stream":"out","continued":false,"text":"a\nb"}`, in which `\n` is the JSON escape; write the result; `encode` it. Write `line("2026-12-10T03:00:05Z", Out, false, t)` with `t` 20000 × `a`, read the text back, and `encode` the result. Read `{"kind":"gap","at":"2026-12-10T03:00:05Z","bytes":0,"lines":0}` and `encode` the result | The line whose text holds a line feed; the text that was read, with `at` written as `2026-12-10T03:00:05.000Z`; `Err(LogEncodeError::LineFeed { index: 1 })`. The same line back; `Err(LogEncodeError::TextTooLong { len: 20000 })`. `gap("2026-12-10T03:00:05Z", 0, 0)`; `Err(LogEncodeError::EmptyGap { bytes: 0, lines: 0 })` | J4 | A |
| 49 | The `LogLine` inside e1 and the `LogGap` inside g3 | Write each; read each written text as its type. Read C1 as `LogLine` and C3 as `LogGap`. Read `{"at":"2026-12-10T03:00:05.100Z","bytes":86}` as `LogGap` and `{"at":"2026-12-10T03:00:02.500Z","stream":"out","text":"x"}` as `LogLine` | `{"at":"2026-12-10T03:00:02.500Z","stream":"out","continued":false,"text":"fetching page 1"}` and `{"at":"2026-12-10T03:00:05.100Z","bytes":86,"lines":2}`; the values back. An error for each of the other four | J5 | A |

Case 47, 54 texts:

- C1 without `kind`; without `at`; without `stream`; without `continued`; without `text`.
- C3 without `kind`; without `at`; without `bytes`; without `lines`.
- C1 with `kind` set to `"Line"`; to `"note"`; to `"out"`; to `1`; to `null`. With `at` set to `"2026-12-10T03:00:02+00:00"`; to `1`; to `null`. With `stream` set to `"Out"`; to `"gap"`; to `null`. With `continued` set to `"false"`; to `0`; to `null`. With `text` set to `5`; to `null`; to `["a"]`. With a new member `extra` set to `1`; `bytes` set to `86`; `lines` set to `2`; `position` set to `"0"`.
- C3 with `bytes` set to `-1`; to `1.5`; to `"86"`; to `null`. With `lines` set to `-1`; to `2.5`; to `"2"`; to `null`. With a new member `extra` set to `1`; `text` set to `"x"`; `stream` set to `"out"`; `continued` set to `false`. With `at` set to `"yesterday"`.
- In the text: C3 with `"bytes":86` replaced by `"bytes":18446744073709551616`; C3 with `"bytes":86` replaced by `"bytes":86.0`; C1 with `"kind":"line"` replaced by `"kind":"line","kind":"line"`; C1 with `"continued":false` replaced by `"continued":false,"continued":false`.
- The JSON texts `"line"`, `"gap"`, `5`, `true`, `null`, `[]` and `{}`.

## Schemas

A schema is taken with `schemars::schema_for!` and turned into a `serde_json::Value`. Where a property is a reference, `{"$ref": "#/$defs/Name"}`, the test follows it into `$defs` of the same document before it looks at the property.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 50 | None | The schema of `LogPosition`. The schema of a struct, defined in the test with `#[derive(schemars::JsonSchema)]`, that has one member `next: LogPosition` | `type` is `string` and `pattern` is exactly the pattern that statement K1 gives. In the struct, the property `next` has the same `type` and `pattern` in place, with no `$ref`, and the document has no `$defs` | K1 | A |
| 51 | None | The schema of `LogStream`. Collect the allowed texts: from an `enum` list, or from the `const` of every entry of a `oneOf` list; every such entry has `"type": "string"` | Exactly the two texts `err` and `out` | K2 | A |
| 52 | None | The schema of `LogEntry` | `oneOf` has two entries. The first: `type` is `object`; `additionalProperties` is `false`; the property `kind` has `const` equal to `line`; `required` names exactly `kind`, `at`, `stream`, `continued`, `text`, and `properties` has exactly these five; `continued` has the type `boolean`; `text` has the type `string`, no `maxLength` and no `pattern`; `stream` allows exactly `err` and `out`, collected as in case 51; `at` has the type `string` and the `pattern` that the schema of `Timestamp` has, which the test takes from `schemars::schema_for!(Timestamp)`. The second: `type` is `object`; `additionalProperties` is `false`; `kind` has `const` equal to `gap`; `required` names exactly `kind`, `at`, `bytes`, `lines`, and `properties` has exactly these four; `at` as in the first; `bytes` and `lines` have the type `integer` and `minimum` equal to 0 | K3, K5 | A |
| 53 | None | The schemas of `LogLine` and of `LogGap` | Both: `type` is `object` and `additionalProperties` is `false`. For `LogLine`, `required` and `properties` name exactly `at`, `stream`, `continued`, `text`. For `LogGap`, exactly `at`, `bytes`, `lines` | K4 | A |
| 54 | None | A function with the bound `T: schemars::JsonSchema` is called for `LogStream`, `LogPosition`, `LogLine`, `LogGap` and `LogEntry` | It compiles | Section 5, “Derives” | A |

## General

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 55 | The inputs of the list “Case 55” below | For each input: `LogEntry::decode`, `LogHeader::decode`, and `parse::<LogPosition>()` of `String::from_utf8_lossy` of it. Then, for every `header_len` in 0, 1, 11, `usize::MAX`, every `at` in 0, 1, 45, `u64::MAX - 1`, `u64::MAX`, and every `size` in 1, 86, `u64::MAX - 1`, `u64::MAX`: build `LogMap::without_gap(header_len)` and `LogMap::with_gap(header_len, pos(at), &note)` with a note of `size` bytes and `size` lines at `Timestamp::MAX`, and call `offset_of(pos(v))` and `position_of(v)` on both for every `v` in 0, 1, 45, 131, `u64::MAX / 2`, `u64::MAX - 1`, `u64::MAX` | Every call returns; the test does not look at the values | G1 | A |
| 56 | None | Functions with trait bounds are called for the types. `Debug + Clone + PartialEq + Eq + Send + Sync + 'static`: `LogStream`, `LogPosition`, `LogLine`, `LogGap`, `LogEntry`, `LogHeader`, `LogMap`. `Copy`: `LogStream`, `LogPosition`, `LogGap`, `LogHeader`, `LogMap`. `Hash`: `LogStream`, `LogPosition`. `Ord`: `LogPosition`. `Default`: `LogPosition`, `LogHeader`. `std::error::Error + Clone + PartialEq + Eq + Send + Sync + 'static`: `LogPositionError`, `LogEncodeError`, `LogDecodeError`, `LogHeaderError`. Then a `HashSet` is built from `pos(1)`, `pos(1)`, `pos(2)` | It compiles; the set has two elements | G2 | A |

Case 55, each input on its own:

- no bytes; one byte `00`; 29 bytes `00`; 29 spaces; 29 line feeds; 29 bytes `FF`; 16413 bytes `FF`; 16413 × `9`; 100000 × `a`; 8300 × `é`;
- `"2026-12-10T03:00:02.500Z gap bytes=99999999999999999999999999999999 lines=1"`;
- `"pero-log 99999999999999999999999999999999999999999\n"`; `"pero-log 1 gap=99999999999999999999999999999999999999999\n"`;
- `"pero-log 1 gap="` followed by 100000 × `9` and a line feed; `"pero-log "` followed by 100000 × `1` and a line feed;
- for every byte value from 0 to 255: that one byte; `"2026-12-10T03:00:02.500Z out x"` followed by that byte; `"pero-log 1"` followed by that byte.

## Unit tests: kind U, written by the developer

**These four cases are not acceptance tests. The developer writes each of them as a unit test in `crates/pero-contracts/src/step_log/`.** The name of each test function starts with `case_` and the number of its case, for example `case_57_note_length_for_every_number_of_digits`, so that case 61 and the code reviewer find it. They are bulk checks over many inputs, which is why they sit next to the code.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 57 | For every `b` from 1 to 20 and every `l` from 1 to 20, 400 pairs: the note `gap("2026-12-10T03:07:40Z", 10^(b-1), 10^(l-1))`, whose numbers have `b` and `l` digits | Take the bytes of the note and their length `n`. Build `LogMap::with_gap(18, pos(45), &note)` and call `offset_of(pos(45 + bytes))`, `position_of(63 + n)` and `position_of(63 + n - 1)` | `n` is `43 + b + l`. The offset is `63 + n`; the positions are `pos(45 + bytes)` and `pos(45)` | W6, M3 | **U** |
| 58 | The line of e1, 44 bytes; the line of g3, 45 bytes; the headers `b"pero-log 1\n"` and `b"pero-log 1 gap=45\n"` | `decode` of every beginning of the line of e1, of the lengths 0 to 44. `decode` of every beginning of the line of g3, of the lengths 0 to 45. `LogHeader::decode` of every beginning of each header | For e1: `Err(Prefix { start })` with `start` equal to the beginning, for the lengths 0 to 28; `Ok` with the line whose text is the first `len - 29` bytes of `fetching page 1`, for the lengths 29 to 44. For g3: `Err(Prefix { start })` with the beginning, for 0 to 28; `Err(Gap { text })` with `text` equal to what follows the prefix, for 29 to 44; `Ok(g3)` for 45. For a header: `Err(LogHeaderError::Malformed { .. })` for every beginning shorter than the header, and `Ok` for the whole header | R4, R5, R6, H4 | **U** |
| 59 | The line of e2, 51 bytes | For every index from 0 to 28, three changed copies of the line: the byte at the index replaced by `x`; by a line feed; by the byte `FF`. For every index from 29 to 50: the byte replaced by `x` | For an index below 29: `Err(Prefix { .. })`; `Err(LineFeed { index })` with that index; `Err(NotUtf8 { valid_up_to })` with that index. For an index from 29 on: `Ok` with a `LogEntry::Line` | R3, R4 | **U** |
| 60 | The lines `"2026-12-10T03:00:02.500Z out fetching page 1"`, `"2026-12-10T03:00:04.250Z err+x"`, `"2026-12-10T03:00:05.100Z gap bytes=86 lines=2"`, `"2026-12-10T03:00:05.100Z gap bytes=10 lines=100"`; the headers `b"pero-log 1\n"` and `b"pero-log 1 gap=45\n"` | For every line, every index in it and every byte value from 0 to 255: replace the byte at the index by the value and `decode` the result; when that is `Ok`, take the bytes of the entry. The same for every header with `LogHeader::decode`; when that is `Ok` with a header and a length, `encode` the header | Whenever `decode` accepts a changed line, the bytes of the entry are that changed line and a line feed; more than 1000 changed lines are accepted. Whenever `LogHeader::decode` accepts a changed header, `encode` writes exactly the first bytes of the changed header, as many as the returned length | R2, H2 | **U** |
| 61 | The task worktree, after development | `cargo test -p pero-contracts --lib -- case_57_ case_58_ case_59_ case_60_` | The command succeeds. Its output lists at least one passed test whose name contains `case_57_`, one with `case_58_`, one with `case_59_` and one with `case_60_`, all under `step_log` | Cases 57 to 60 | C |

## Workspace

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 62 | The local diff between main and the task branch | Read the code of `src/step_log/` | Every public item has a documentation comment that says what the member or the function means, as section 5 does. The module documentation describes the file format of section 5.1: the header, the layout of an entry, the note, the position. It also gives, in short, the rules that the writer and the reader of a file keep: the rules of a whole file, with masking before cutting (F6), how a file changes (F7), and one handle for one request (F8.1). Everything is in English | X3 | R |
| 63 | The same diff | Read the code of `src/step_log/` | The module opens no file, reads no clock and no environment, and does not use Tokio. It names no file and no folder. It has no marker but `out`, `err` and `gap` and no member of the header but `gap`. Outside tests it has no `unwrap`, `expect` or `panic` | G3 | R |
| 64 | The task worktree, after development | `scripts/check.sh` | It ends with “all checks passed” and the exit code 0 | X1 | C |
| 65 | The task worktree, after development | `git diff main...HEAD -- crates/pero-contracts/src/lib.rs` | Four added lines and no removed line: the three documentation lines and the line `pub mod step_log;` of section 3 of the specification, at the places it names | X2 | C |
| 66 | The task worktree, after development | `git diff --name-only main...HEAD` | Every path is `crates/pero-contracts/src/lib.rs` or `docs/open-questions.md`, or lies under `crates/pero-contracts/src/step_log/`, `tests/acceptance/tests/contracts_step_log/` or `tasks/015-contracts-log/`. So no `Cargo.toml` and not `Cargo.lock` | X2, section 9 | C |

## Coverage

| Statement | Cases |
| --- | --- |
| Sections 4 and 5 (names, layout, derives) | 1, 2, 54, 56 |
| G1 | 55 |
| G2 | 56 |
| G3 | 63 |
| S1, S2 | 3, 4 |
| P1, P2 | 5 |
| P3 | 6 |
| P4 | 7 |
| P5 | 8 |
| W1 | 9, 10, 11 |
| W2 | 12 |
| W3 | 13 |
| W4 | 14 |
| W5 | 13, 15 |
| W6 | 15, 57 (U) |
| W7 | 16 |
| W8 | 17 |
| R1 | 18, 19 |
| R2 | 19, 60 (U) |
| R3 | 21, 22, 23, 25, 59 (U) |
| R4 | 24, 58 (U), 59 (U) |
| R5 | 18, 20, 58 (U) |
| R6 | 26, 27, 58 (U) |
| R7 | 28 |
| H1 | 29 |
| H2 | 30, 60 (U) |
| H3 | 31, 32 |
| H4 | 32, 58 (U) |
| H5 | 33 |
| H6 | 34 |
| M1 | 35 |
| M2 | 36, 37 |
| M3 | 37, 57 (U) |
| M4 | 38 |
| M5 | 39 |
| F1 | 11, 40 |
| F2 | 41, 42 |
| F3 | 41, 42, 43 |
| F4 | 41 |
| F5 | 44 |
| F6 | No test of its own: these are rules for the writer of a file, task 121. E1 to E4 keep them, and cases 40 to 44 read those files. F6.8 cannot be checked through this module, which masks nothing and knows no secret value; the tests for it belong to 121 and are named in section 10 of the specification |
| F7 | No test of its own: these are rules for the writer of a file over time, task 121, and no function of the module opens or changes a file. E1 to E4 are versions that keep them, and cases 67 and 68 read them in the order of time |
| F8 | F8.1 has no test here: the reader’s part, one handle for one request, is for task 112 and needs a file. F8.2: 68. F8.3: 67 |
| J1 | 45 |
| J2 | 46 |
| J3 | 47 |
| J4 | 48 |
| J5 | 49 |
| J6 | None: not part of the contract |
| K1 | 50 |
| K2 | 51 |
| K3, K5 | 52 |
| K4 | 53 |
| X1 | 64 |
| X2 | 65, 66 |
| X3 | 62 |
