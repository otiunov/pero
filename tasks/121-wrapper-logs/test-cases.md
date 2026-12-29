# 121-wrapper-logs: test cases

Design iteration 2. The statements are those of `spec.md`: section 5 (B, O, V, M, G, H, J, I, Y) and section 7 (XL). “120 S6” is a statement of the 120 specification, “015 F6.8” one of the 015 specification.

Kinds:

- **A** acceptance test, written by the acceptance test author before development, from the specification and without reading the implementation. Frozen. Cases 1 to 45 and 130 to 133 are the new target `tests/acceptance/tests/wrapper_logs_pure/` and start no process. Cases 51 to 74 and 134 are the new target `tests/acceptance/tests/wrapper_logs/` and start a real `pero wrapper` through the launcher of the harness.
- **U** unit test, written by the developer inside `crates/pero-wrapper`.
- **C** a check of the code, made by the code reviewer by reading.
- **I** integration: a command that the developer and the integration tester run.

The numbers 46 to 50, 75 to 79 and 100 to 109 are not used. No case of iteration 1 changed its number. The cases that iteration 2 added have the numbers 130 to 138, and each stands as a last row of the table it belongs to: 130 and 131 with the mask, 132 and 133 with the encoder, 134 with the capture, 135 and 136 with the unit tests, 137 and 138 with the checks of the code.

## Safety rules for every test

Section 6 of the 120 specification (X1 to X11) and section 7 of this one (XL1 to XL11) bind every case here. In short:

- No test calls `pero_platform::send_signal`, and no test and no test command runs `kill`, `pkill` or `killall` (120 X2). A test asks the product to signal only a step that the test itself started and still holds (120 X3): cases 63 to 66 and 69, and nothing else.
- Cases 1 to 45 and 130 to 133 start no process at all and name neither `Launcher`, `launcher`, `Sandbox::start_daemon` nor `pero_exe` (XL2). They and the unit tests outside `real` are the only tests that may be run on a tree with unfinished code.
- Every command below ends by itself within 30 seconds, also when the test fails or the product does nothing, and so does everything that a command leaves behind (XL3). That holds with a wrapper that reads nothing, too: no command writes more to one stream than an empty pipe takes without a reader, which is 65 536 bytes on both systems, unless the test has seen everything written before in the log. The table of the commands says how much each one writes. A process that a command leaves behind is never signalled.
- A real wrapper is started only through `pero_acceptance::launcher` and awaited only through `wait_for` and `pero_acceptance::wait_wrapper` (120 X10). One test starts one other child itself: case 134 runs `/bin/sh -c` with its own command, which ends at once (XL11).
- A unit test of the capture has no watchdog, so it is built to fail and not to hang: its sources and its waits have a bound (“Unit tests”, XL4).
- No case stops a step in which a process outlives the shell (XL5), and no case writes more than 1 MiB into a log (XL6).
- Every value to mask is plainly made up (XL9).
- The output of a test run goes to a file (XL8), and after a run the session looks for leftovers as case 125 says (XL7).

## Conventions of cases 1 to 45 and 130 to 133

- T0 is the `Timestamp` `2026-12-25T03:00:00.000Z`, and “T0 + n s” is that time and n seconds. `Out` and `Err` are `LogStream::Out` and `LogStream::Err`.
- “The mask of v1, v2, …” is `Mask::new([v1, v2, …])`.
- **`masked(values, pieces)`**: `stream = Mask::new(values).stream()`; one empty `out`; `stream.push(piece, &mut out)` for every piece in order; `stream.finish(&mut out)`; the result is the bytes of `out`.
- **`ref_mask(values, stream)`** is code of the test, written from M2 in the plainest way: a flag per byte of the stream, set for every byte inside any place where the stream holds the bytes of a value that is not empty; then every longest run of flagged bytes becomes `***`.
- **`ref_held(values, stream)`** is code of the test, written from M5: the length of the longest end of `stream` that equals a beginning of a value that is not empty, where a whole value counts as a beginning of itself; 0 when there is none.
- **`ref_cut_off(values, stream)`** is code of the test, written from M6: the flags of `ref_mask` for the whole of `stream`; then only the bytes in front of the last `ref_held(values, stream)` bytes are taken, and among them every longest run of flagged bytes becomes `***` and every other byte stays.
- **The lines of `out`**: `out` is cut at line feeds; it must end with a line feed or be empty; every piece is given to `LogEntry::decode`, which must return a `LogEntry::Line`. A line is written here as (time, stream, continued, text).
- **`ref_entries(values, bytes)`** is code of the test, written from V1 to V4: `text = String::from_utf8_lossy(bytes)`; `ref_mask(values, text)`; cut at line feeds, where what follows the last line feed is a line only when it is not empty; every line becomes one entry, or, when it has more than 16 384 bytes, several: each takes as many whole characters as fit into 16 384 bytes, and all but the first are continued. The result is a list of (continued, text).
- **Generated** inputs come from a generator inside the test: xorshift on 64 bits (`x ^= x << 13; x ^= x >> 7; x ^= x << 17`), started with the seed that the case names, with its draws in a fixed order. So every run tests the same inputs, and the test reads neither the time nor the randomness of the system. The case says what is generated, how many, and how a stream is divided.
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
| 10 | Generated, seed `0x9E3779B97F4A7C15`: 20 000 rounds. A round takes one of the alphabets {`a`, `b`}, {`a`, `b`, `c`, a line feed} and {`a`, `é`, `€`, `*`, `b`}; 1 to 4 values of 1 to 5 letters; a stream of 0 to 23 letters | For every position `i`: `masked` with the stream divided at `i`. Then `masked` with pieces of 1 to 7 random bytes. After every `push` look at `held()` | Every result equals `ref_mask(values, stream)`. `held()` is never above `longest()`, and it equals the length of the longest end of the bytes pushed so far that is a beginning of a value | M2, M4, M5 | A |
| 11 | The mask of `é€` and `€a`; the stream `xé€a€ay` | (a) `masked` undivided. (b) One `push` per character, and after each call `std::str::from_utf8` of `out` | (a) `x***y`: the two values overlap in `é€a`, and `€a` follows directly, so all is one run. (b) `out` is valid UTF-8 after every call, and the end result is the same | M2, M8 | A |
| 12 | (a) The mask of 1 000 values, the texts `value-0000-not-real` to `value-0999-not-real`; the stream is `[value-0007-not-real] [value-0999-not-real] [value-1000-not-real]`. (b) The mask of one value, 4 096 times `a`; the stream is 100 000 times `a` | (a) `masked` undivided and with one byte per piece. (b) `masked` in pieces of 1 000 bytes, with `held()` after every push | (a) `[***] [***] [value-1000-not-real]` both ways. (b) `***`, and `held()` is 1 000, 2 000, 3 000, 4 000 after the first four pushes and 4 096 after every later one | M2, M4, M5, M9 | A |
| 13 | The mask of `tok-121-not-real`; its stream after `push` of `abc tok-121-` | `format!("{:?}")` and `format!("{:#?}")` of the mask and of the stream | No text holds `tok-121`, `not-real` or `abc` | I3 | A |
| 130 | (a) The mask of `secret`. (b) The mask of `ab` and `bcd`. (c) The mask of `secret`. (d) The mask of `aa`. (e) `Mask::default()`. (f) The mask of `secret`. Each with a new stream `s` and an empty `out` | (a) `push` of `xxsec`; `s.cut_off()`; `push` of `ret!`; `finish`. (b) `push` of `ab`; `push` of `c`; `cut_off`. (c) `push` of `a secret`; `cut_off`. (d) `push` of `aaaa`; `cut_off`. (e) `push` of `abc`; `cut_off`. (f) `cut_off` alone. Look at `out` and `s.held()` after each call | (a) `xx` and 3; `xx` and 0; `xxret!` and 0; `xxret!` and 0: the held bytes `sec` are dropped, and no occurrence spans the `cut_off`. (b) nothing and 2; `***` and 2; `***` and 0. (c) `a ` and 6; `a ` and 0: a value that stands whole at the end is dropped with the held bytes and gets no replacement. (d) `***` and 2; `***` and 0. (e) `abc` and 0; `abc` and 0. (f) nothing and 0 | M6, M7, M10 | A |
| 131 | Generated, seed `0x0121013100000001`: 20 000 rounds as case 10 describes them | For every position `k` from 0 to the length of the stream: a new stream of the mask; `push` of `stream[..k]` in pieces of 1 to 7 random bytes; note `h = held()`; `cut_off()`; look; then `push` of `stream[k..]` in one piece and `finish` | `h` equals `ref_held(values, stream[..k])`. After the `cut_off`, `held()` is 0 and `out` equals `ref_cut_off(values, stream[..k])`. `out` also equals the first `k − h` bytes of `stream` masked with the flags that `ref_mask` computes for the whole `stream`: no byte of an occurrence that the writer went on to complete was appended as it is. What the last two calls append is `ref_mask(values, stream[k..])` | M5, M6 | A |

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
| 21 | Generated, seed `0x0121002100000001`: 5 000 streams of 0 to 11 bytes from the bytes `61 0A C3 A9 E2 82 AC F0 9F 98 80 FF` | For every two positions `i ≤ j`: a new `enc`, `push` of the three parts, `end`; compare the list of (continued, text) of the lines | Equals `ref_entries(no values, stream)` | V1, V8 | A |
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
| 33 | Generated, seed `0x0121003300000001`. A round takes 0 to 2 values of 1 to 4 letters from {`a`, `b`, `é`, a line feed}. A *short part* is one of `a`, `b`, `é`, `€`, a line feed and the byte `FF`; `RUN` is 16 380 times `x`. **2 000 short rounds:** the stream is 0 to 30 short parts. **200 long rounds:** the stream is 0 to 3 short parts, `RUN`, and 2 to 12 short parts; every second long round adds `RUN` and 2 to 12 short parts once more. The stream goes to `Out` | A new `enc` for the mask of the values for every push sequence; `push` the pieces; `end`. A short round is pushed twice: in pieces of 1 to 3 random bytes, and in pieces of 1 to 7. A long round is pushed once: one piece that ends 4 bytes before the end of the first `RUN`; from there to the end of the short parts behind that `RUN` in pieces of 1 to 3 random bytes; the rest in pieces of 1 to 9 000 random bytes | The list of (continued, text) equals `ref_entries(values, stream)`. Every text has at most 16 384 bytes and no line feed. The cuts fall inside characters and inside values in every round, and around byte 16 384 of a line in every long round. A long stream has at most about 33 000 bytes, and the case pushes about 5 MB in all | V1, V2, V3, V4, V8, V11 | A |
| 34 | Generated, seed `0x0121003400000001`: the rounds of 33, and for every round a second stream that is generated in the same way | The first stream goes to `Out` and the second to `Err`. Both are divided as case 33 says, a short round in pieces of 1 to 3 bytes only, and the calls for the two streams alternate at random; then `end` of both | The lines of each stream, taken apart by their marker, equal `ref_entries` for that stream | V9 | A |
| 35 | The mask of `tok-121-not-real`; `enc` after `push(T0, Out, b"output-bytes tok-121-")` | `format!("{:?}")` and `format!("{:#?}")` of `enc` | No text holds `tok-121`, `not-real` or `output-bytes` | I3 | A |
| 132 | (a) The mask of `tok-121-not-real`. (b) No mask. (c) No mask. (d) The mask of `s3cr3t-not-real`. (e) No mask. (f) The mask of `tok-121-not-real`. (g) The mask of `é€`. Each with a new `enc` | (a) `push(T0, Out, b"last tok-121-not-re")`, look; `cut_off(T0 + 1 s, Out)`, look; `push(T0 + 2 s, Out, b"al\n")`. (b) `push(T0, Out, [0x61, 0xE2, 0x82])`; `cut_off(T0 + 1 s, Out)`. (c) `push(T0, Out, b"done\n")`; `cut_off(T0 + 1 s, Out)`; and on a new `enc`, `cut_off(T0, Out)` and `cut_off(T0, Err)`. (d) `push(T0, Out, b"key=s3cr3t-not-real")`; `cut_off(T0 + 1 s, Out)`. (e) `push(T0, Out, …)` of 16 384 times `x` and `y`; `cut_off(T0 + 1 s, Out)`. (f) `push(T0, Out, b"o tok-")`; `push(T0, Err, b"e tok-")`; `cut_off(T0 + 1 s, Out)`; `end(T0 + 2 s, Err)`. (g) `push(T0, Out, [0x78, 0xC3, 0xA9, 0xE2, 0x82])`; `cut_off(T0 + 1 s, Out)` | (a) The push appends nothing. The `cut_off` appends (T0 + 1 s, Out, false, `last ` with its space at the end): the held bytes are dropped. The last push appends (T0 + 2 s, Out, false, `al`): the stream began anew. (b) One line (T0 + 1 s, Out, false, `a`): the character that is not complete is dropped, and there is no U+FFFD. (c) The push appends the line `done`, and no `cut_off` appends anything. (d) One line (T0 + 1 s, Out, false, `key=`): the value is not in it, and neither is `***`. (e) The push appends (T0, Out, false, 16 384 times `x`); the `cut_off` appends (T0 + 1 s, Out, true, `y`). (f) (T0 + 1 s, Out, false, `o `), then (T0 + 2 s, Err, false, `e tok-`): the `cut_off` of one stream leaves the other as it is, and `end` writes what `cut_off` drops. (g) One line (T0 + 1 s, Out, false, `x`): the held `é` and the bytes of the `€` that is not complete are dropped | V12, V9, V10, M6, I5 | A |
| 133 | The mask of `clé-€-not-real`, which has 17 bytes: `é` has 2 and `€` has 3. The stream is `a `, the value, ` b` and a line feed: 22 bytes | For every two positions `i ≤ j` from 0 to 22: a new `enc`; `push(T0, Out, …)` of `stream[..i]`, of `stream[i..j]` and of `stream[j..]`; `end(T0, Out)` | Every time exactly one line, (T0, Out, false, `a *** b`): the value is masked also where a cut falls inside `é` or inside `€`. That is 276 pairs | V1, V2, I5, 015 F6.8 (a value in two reads, cut inside a character) | A |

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

## Conventions of cases 51 to 74 and 134

As in the test cases of 120, “Conventions of the acceptance tests”, with these differences. The target has its own `support.rs`; it does not include the one of `wrapper_run`.

- `sb` is `Sandbox::new()`; T0 is `t0()`. The test is `#[tokio::test(flavor = "local")]`, and `launcher` is `pero_acceptance::launcher(&sb)`.
- `work` is the folder `work` and `attempt` the folder `attempt`, both below `sb.apps_root()` and created by the test. The result file is `attempt/attempt-1.result.json` and the log file is `attempt/attempt-1.log`.
- **“The step of COMMAND”** is `StepStart::new(RunId::new(t0(), 7), StepKey::Step(StepId::new("s").unwrap()), 1, COMMAND, <work>, <the result file>).env({"PATH": STEP_PATH}).log_file(<the log file>)`, followed by `.mask(…)`, `.timeout(…)` and `.grace(…)` where the case names them, and with more variables in the environment where the case names them.
- **“Start”**, **“the result”**, **“the wrapper ends with 0”**, “wait for `x.txt`”, “write `go.txt`” and “move the clock by d” are as in 120. Every result is checked for its format, run id, step, attempt 1 and `started_at == T0`. Every case ends with “the wrapper ends with 0” unless it says otherwise.
- **“The log”** is read as section 8.3 of the specification says: the whole file; the first 11 bytes are the header, and `LogHeader::decode` gives no note; every piece that ends with a line feed is a `LogEntry::Line`; bytes after the last line feed are left out. It is a list of lines (time, stream, continued, text). **“The final log”** is the log read after the wrapper has ended; the file then ends with a line feed or is the header alone.
- “The `out` lines” and “the `err` lines” are the lines of one stream, in the order of the file.
- “Wait until the log has n lines” is `wait_for` until the log, read anew at every look, has at least n lines.
- “Write `go-<r>.txt`” puts a file of that name into `work`, as “write `go.txt`” does. Both are functions of the `support.rs` of this target and need nothing of the harness but `wait_for` (specification, 8.3).

## The commands

The third column is what the command writes to one stream at most, which XL3 holds against the 65 536 bytes that an empty pipe takes.

| Name | Command | Writes to one stream | Ends by itself after |
| --- | --- | --- | --- |
| BOTH | `echo hello; echo oops >&2` | 6 bytes | at once |
| COUNT | `i=0; while [ $i -lt 200 ]; do echo line-$i; echo e-$i >&2; i=$((i+1)); done` | 1 690 bytes | at once |
| STEPS | `echo one; i=0; while [ ! -f go1.txt ] && [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done; echo two >&2; i=0; while [ ! -f go2.txt ] && [ $i -lt 100 ]; do sleep 0.1; i=$((i+1)); done; echo three` | 10 bytes | 23 s: two gates of 100 rounds (200 rounds took 23 s in 120) |
| NOEND | `printf 'no newline'` | 10 bytes | at once |
| LONG | `printf '%020000d\n' 0` | 20 001 bytes, in one piece | at once |
| BYTES | `printf 'a\377b\n'` | 4 bytes | at once |
| BIG | below | At most 11 490 bytes in a round, and the next round only after the test has seen this one in the log; 91 520 bytes in all | About 2 s when the test answers. When it does not: 23 s, the 200 rounds that all its gates share, and then it leaves with the code 9 |
| STDIN | `if read line; then echo data > stdin.txt; else echo eof > stdin.txt; fi` | nothing | at once |
| LASTWORDS | `echo last words >&2; exit 3` | 11 bytes | at once |
| TOKEN | `echo "token=$TOKEN"; echo "again $TOKEN" >&2; echo plain` | 29 bytes | at once |
| PARTS | `printf 'A tok-121-'; echo ready > ready.txt; i=0; while [ ! -f go.txt ] && [ $i -lt 200 ]; do sleep 0.1; i=$((i+1)); done; printf 'not-real B\n'` | 21 bytes | 23 s |
| SLEEPLOG | `echo before; echo ready > ready.txt; exec sleep 25` | 7 bytes | 25 s |
| TRAPLOG | `trap 'wait; echo stopping; exit 7' TERM; sleep 25 & echo ready > ready.txt; wait` | 9 bytes | 25 s |
| STUBBORNLOG | `trap 'echo term > term.txt' TERM; echo begin; (trap '' TERM; echo ready > ready.txt; exec sleep 25) & wait; wait; wait` | 6 bytes | 25 s |
| EARLY | `echo started > started.txt; exec sleep 25` | nothing | 25 s |
| SOON | `echo first; (sleep 1; echo late) & exit 0` | 11 bytes | 1 s |
| HOLDER | `echo before; (sleep 20; echo late) & echo done` | 12 bytes, and 5 more from the process it leaves behind | 20 s: the process it leaves behind |
| RAN | `echo ran > ran.txt` | nothing | at once |
| FDS | below | nothing | at once |

BIG, in one line:

```text
n=0; r=0; while [ $r -lt 16 ]; do i=0; while [ $i -lt 200 ]; do if [ $r -lt 8 ]; then echo "e $r $i ................................................" >&2; else echo "o $r $i ................................................"; fi; i=$((i+1)); done; while [ ! -f go-$r.txt ] && [ $n -lt 200 ]; do sleep 0.1; n=$((n+1)); done; if [ ! -f go-$r.txt ]; then exit 9; fi; r=$((r+1)); done
```

FDS, in one line:

```text
for fd in 3 4 5 6 7 8 9; do ( : >&$fd ) 2>/dev/null && echo open-$fd >> fds.txt; done; exec 7</dev/null; ( : >&7 ) 2>/dev/null && echo probe-ok >> fds.txt
```

BIG writes 16 rounds of 200 lines: the rounds 0 to 7 to standard error and the rounds 8 to 15 to standard output. A line is `e` or `o`, the number of the round, the number of the line in its round and 48 dots, with one space between them. A round has 11 290 bytes, and 11 490 from round 10 on; in all 90 320 bytes go to standard error and 91 520 to standard output, each more than a pipe holds. After every round the command waits for the file `go-<round>.txt`. All its gates share one budget of 200 rounds of a tenth of a second; a command whose file does not come within that budget writes nothing more and leaves with the code 9.

FDS tries the descriptors 3 to 9 and adds a line `open-<n>` to `fds.txt` for each one that is open. Then it opens descriptor 7 itself and adds `probe-ok` when the same look finds it, which shows that the look works in this shell. It writes nothing to its standard output or standard error. `sh` names descriptors of one digit only, so nothing above 9 is looked at.

SLEEPLOG, TRAPLOG, STUBBORNLOG and EARLY are SLEEP, TRAP, STUBBORN and EARLY of 120 with one `echo` to the output added; what they do under a stop is described there. SOON and HOLDER leave a process behind that holds the two pipes: the one of SOON ends after a second, the one of HOLDER after 20 seconds, when it writes into a pipe that nobody reads and ends. No command depends on whether the shell replaces itself with its last command (120, section 7.4).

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
| 58 | The step of BIG | Start; then for every round r from 0 to 15: wait until the log has 200·(r + 1) lines, note the number of lines of that look, write `go-<r>.txt`. Then the result; the wrapper ends with 0; the final log | `exited 0`, no `stop`. The look that ended the wait of round r found exactly 200·(r + 1) lines. The final log has 3 200 lines, none continued: the `err` lines are `e 0 0 …` to `e 7 199 …`, in the order of the rounds and of the lines in a round, and the `out` lines are `o 8 0 …` to `o 15 199 …` in the same order, each with its 48 dots. So every round was in the file before the command went on, and each stream took more than a pipe holds | O3, O4, O5 | A |
| 59 | The step of STDIN | As 51 | `exited 0`; `stdin.txt` in `work` is `eof` + line feed; the log file is the header alone | O1 | A |
| 60 | The step of LASTWORDS | As 51 | `exited 3`, no `stop`. The log is [(T0, Err, false, `last words`)] | O6, H5 | A |
| 61 | The step of TOKEN, with the variable `TOKEN` = `tok-121-not-real` in the environment and `.mask(["tok-121-not-real"])` | As 51; then read the bytes of every file in `attempt` | The `out` lines are `token=***` and `plain`; the `err` line is `again ***`. No file in `attempt` holds the bytes `tok-121-not-real` | I5, B1, O4 | A |
| 62 | The step of PARTS with `.mask(["tok-121-not-real"])` | Start; wait for `ready.txt`; read the bytes of the log file; write `go.txt`; the result; the final log | At the first read the file is the header alone. The final log is [(T0, Out, false, `A *** B`)], and the bytes of the file hold neither `tok-121-` nor `not-real` | I5, V5, M5 | A |
| 134 | The folder `base` below `sb.apps_root()`, created by the test. The step of FDS | First the test runs `/bin/sh -c FDS` itself (XL11): `std::process::Command` with the working directory `base`, the environment `PATH` = `STEP_PATH` alone, `/dev/null` for its three standard descriptors, and `status()`. Then: Start; the result; the wrapper ends with 0; the final log. When the two files `fds.txt` differ, the test does all of this once more, with the folders `base2`, `work2` and `attempt2`, and compares the files of that second round | The child of the test ends with the code 0. `exited 0`, no `stop`. `fds.txt` in `work` equals `fds.txt` in `base` byte for byte, in the first round or in the second, and its last line is `probe-ok`. The final log is the header alone | O2, Y7, XL11 | A |

In case 54 the first entry is in the file before the test moves the clock, so its time is T0; the command writes `two` only after the test has moved the clock and written `go1.txt`, so the wrapper reads it at T0 + 5 s. The same holds for `three`.

Case 58 fails without leaving anything blocked. With a wrapper that does not read, or that reads standard output to its end before it looks at standard error, round 0 never reaches the file: the wait of the test runs into the watchdog, and the test fails. The command meanwhile has one round in a pipe, 11 290 bytes of the 65 536 that the pipe takes, waits at its gate, and leaves with the code 9 when its budget is used up. No write blocks in a later round either: before round r + 1 is written the test has seen round r in the file, so the wrapper has read it and the pipe is empty again. That the wrapper goes on reading one pipe while a writer fills the other and waits, which the BIG of iteration 1 was to show with a command that could block for ever, is unit case 136: there the writer is a task of the test, and a capture that fails it is a panic and not a blocked shell.

Case 134: the `fds.txt` of `base` lists what the test process hands to every child it starts, and a step must hold exactly that and nothing of the wrapper: not the reading ends of the two pipes, not the log file, not the pipe on which the document came, not a descriptor of the runtime. The comparison is with that list and not with an empty one, because a test process may itself hold a descriptor that its children inherit, and the wrapper hands such a descriptor on (LIM17). The comparison is repeated once when it fails, because a test binary runs its tests on several threads: on macOS `std` creates a pipe and marks it as not inherited in a second call, and a child that another thread starts between the two calls inherits that pipe once. A wrapper that hands a descriptor of its own to a step does so in every round. Descriptors above 9 are left to check 116.

## Acceptance tests with a real wrapper: stopping, and processes left behind

Timeout `1m` and grace `10s` where a case names a timeout.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 63 | The step of SLEEPLOG, timeout `1m` | Start; wait for `ready.txt`; wait until the log has 1 line; move the clock by 60 s; the result; the final log | `signaled 15`, `stop` `timeout`, `ended_at == T0 + 60 s`. The log is [(T0, Out, false, `before`)] | O7, H1, H5, 120 T3 | A |
| 64 | The step of TRAPLOG, timeout `1m` | Start; wait for `ready.txt`; move the clock by 60 s; the result; the final log | `exited 7`, `stop` `timeout`, `ended_at == T0 + 60 s`. The `out` lines are [(T0 + 60 s, Out, false, `stopping`)]: output that is written during the stop is captured. The `err` lines are not asserted | O3, O7 | A |
| 65 | The step of STUBBORNLOG, timeout `1m`, grace `10s` | Start; wait for `ready.txt`; wait until the log has 1 line; move the clock by 60 s; wait for `term.txt`; move the clock by 10 s; the result; the wrapper ends with 0; the final log | `signaled 9`, `stop` `timeout`, `ended_at == T0 + 70 s`. The log is [(T0, Out, false, `begin`)]. The wrapper ends although the clock is not moved again: after the kill the pipes end | O3, O7, H1 | A |
| 66 | The step of EARLY, no timeout | Start; at once `started.stopper().request_stop()`; then `status = pero_acceptance::wait_wrapper(started).await` | The request returns `Ok(Sent)`. Then one of two: (i) `status` has the code 0, the result holds `signaled 15` with `stop` `requested`, and the log file is the header alone; or (ii) `status` has no code and the signal 15, and neither the result file, nor the log file, nor `.attempt-1.log.tmp`, nor `started.txt` exists | G6, 4.7, 120 R2, R3, R5 | A |
| 67 | The step of SOON | Start; the result; the wrapper ends with 0; the final log. The clock is not moved | `exited 0`, no `stop`, `ended_at == T0`. The `out` lines are `first` and `late`, both with the time T0: the capture went on until the pipes ended, and `ended_at` did not wait for it | H1, H2, H3 | A |
| 68 | The step of HOLDER | Start; wait until the log has 2 lines; then `wait_for` the result file, moving the clock by `LOG_DRAIN` at every look that does not find it; the wrapper ends with 0; the final log | `LOG_DRAIN` is `Duration::from_secs(1)`. `exited 0`, no `stop`, `ended_at` is T0 or later. The final log is exactly [`before`, `done`], both `out`: `late` is not in it | H3, H4, H5, D6, 4.2 | A |
| 69 | The step of SLEEPLOG, no timeout | Start; `stopper = started.stopper()`; wait for `ready.txt`; `stopper.request_stop()`; the result; the final log | `Ok(StopRequest::Sent)`. `signaled 15`, `stop` `requested`, `ended_at == T0`. The log is [(T0, Out, false, `before`)] | O7, 120 R5 | A |

In cases 63 and 65 the test waits for the line in the file before it moves the clock, so the time of that line is T0: the wrapper has read it. In case 64 the command writes `stopping` only after the termination signal, which the wrapper sends at T0 + 60 s, and the clock is not moved again. The case asserts the `out` lines alone: the command writes nothing to its standard error, but a shell may report there the job that its `wait` found ended by a signal, and the command was not run for this design (specification, U6).

Case 66 has two right outcomes, as case 20 of 120 has, because the request races with the start of the wrapper; any third outcome fails.

Case 68: a wrapper that waits for the pipe without a bound ends only when the process of HOLDER ends, after 20 seconds, and then `late` is in the log, so the case fails. The case moves the clock at every look because it cannot see the moment at which the shell is collected (specification, 8.2). As an explanation, and not as something the case asserts, since a test does not look at processes: when the case passes, the wrapper has ended while the process that the command left behind still runs.

### What 122 changes

Nothing in the cases above: no case stops a step in which a process outlives the shell (XL5).

| Cases | Why they hold with 122 as they are |
| --- | --- |
| 51 to 62, 67, 68, 70 to 74, 134 | Nothing is stopped |
| 63, 66, 69 | The command is one process, the shell itself. When it has ended, its group is empty |
| 64 | The trap waits for the `sleep` before the shell exits. When the shell has ended, its group is empty |
| 65 | The grace passes while the shell still runs. The kill of the group comes at the end of the grace in both designs |

### What 123 changes

Nothing: no case writes more than 1 MiB into a log (XL6). The largest log is that of case 58, 274 651 bytes, about 268 KiB. Cases 33 and 34 write no file.

## Acceptance tests with a real wrapper: failures

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 70 | The step of RAN, with the working directory `work/missing`, which does not exist | Start; the result; the wrapper ends with 0 | `NotStarted` with an error text that is not empty and is one line; `ended_at == started_at == T0`; no `stop`. The log file is exactly the header | G7, G8, 120 E3 | A |
| 71 | The step of RAN, with the log file `attempt/missing/attempt-1.log`, whose folder does not exist | Start; the result; the wrapper ends with 0 | `NotStarted { error }`: `error` begins with `cannot create the log file `, the path of the log and `: `, goes on with at least one more character, and holds no line feed. `ended_at == started_at == T0`; no `stop`. `ran.txt` does not exist in `work`, and nothing exists at the path of the log | J1, J5 | A |
| 72 | The log file exists and holds `stale` + line feed; the test holds a handle `old` opened for reading on it. The step of BOTH | Start; the result; the wrapper ends with 0; the final log; read all through `old` | The final log has the two lines of case 51. `old` still gives `stale` + line feed | G2, G6 | A |
| 73 | The step of BOTH built without `.log_file`, with `.mask(["hello"])` | Start; the result; the wrapper ends with 0 | `exited 0`. The folder `attempt` holds the result file and nothing else | B2, B3, D1 | A |
| 74 | The step of COUNT | Start; `wait_for` until the result file exists, and read the bytes of the log file at that look; the wrapper ends with 0; read the bytes again | The two reads are equal, end with a line feed and hold 400 lines | H5 | A |

## Unit tests

Inside `crates/pero-wrapper`. The tests of 120 stay. A test that hands the real sender to the product lives in the module `real` (120 X6). Tests 83 to 92, 135 and 136 give the capture two sources, a `ManualClock`, a sink and, where the case says so, the scripted shell and the recorder of 120 K6, and start no process (Y4).

**No test of the capture can hang.** These tests have no watchdog, because code of the crate does not read real time (specification, 8.2), and 120 X7 allows them on a tree with unfinished code. So each one is built to fail when the capture is wrong, with these three means:

- **A pipe in memory** is one side of `tokio::io::duplex`. A read from it waits while it is empty, so the capture cannot spin on it.
- **A scripted source** is an `AsyncRead` of the test that never waits: every read returns at once what its script says, which is bytes, the end, or an error. A piece of the script that is larger than the buffer of a read is handed out over several reads. The source counts its reads. Where the case says so, it moves the clock inside one of its reads, or it ends when a condition of the case holds. It has a limit of reads that the case names, and the read that passes the limit panics with a text that says what the test was waiting for. A capture that never stops reading therefore fails the test.
- **A bounded wait** is how a test waits for anything that the capture has to bring about: an entry in the sink, a pending sleep, the end of a writer, the end of the capture. The capture, and a writer where there is one, run as tasks of the test, and the test gives them at most 100 000 turns with `tokio::task::yield_now`; then it panics with a text that names what it waited for. No test awaits the capture, a writer or a condition without that bound. A panic inside the task of the capture fails the test when the test joins that task.

| # | Start | Action | Expected | Checks | Kind |
| --- | --- | --- | --- | --- | --- |
| 80 | A `StepStart` without `log_file` and `mask`; one with both; one with `mask` of an empty list | The JSON of the document | The first has neither member; the second has `log_file` as a string and `mask` as a list of strings; the third has no member `mask` | B2, 4.6 | U |
| 81 | The JSON of a document of the 120 form; one with `log_file` only; one with an unknown member | Read each | The first two read, with no log and with a log and no value; the third is rejected | B4, 4.6 | U |
| 82 | A `StepStart` | `log_file("/a")` then `log_file("/b")`; `mask(["x"])` then `mask(["y", "z"])`; then `env`, `timeout`, `grace` | The document has `/b` and the values `y`, `z`; the other members are those that were set | B1 | U |
| 83 | The capture over two pipes in memory, a `ManualClock` at T0, a sink that records every append | Write `a` + line feed to the first; wait until the sink has it; set the clock to T0 + 3 s; write `b` + line feed to the second; close both | The sink got two appends: the entry (T0, Out, `a`), then (T0 + 3 s, Err, `b`). The capture ends, and the clock has no pending sleep | O4, O5, O6, H1, Y2 | U |
| 84 | As 83; the shell is reported as collected at T0 + 1 s while both pipes are open | Wait for the pending sleep; write `late` + line feed; wait until the sink has it; move the clock by 1 s | `next_deadline()` is T0 + 2 s. The entry `late` is in the sink. After the move the capture ends with both pipes still open on the other side | H3, H7 | U |
| 85 | As 84, with the mask of `tok-121-not-real`. After the pending sleep the first pipe gets, in one write, `seen` + line feed + `x tok-121-not`, and the second `also` + line feed + `no end` and the bytes `E2 82` | Wait until the sink has `seen` and `also`; move the clock by 1 s | At the bound the sink gets two more entries, both with the time T0 + 2 s: (Out, false, `x ` with its space at the end) and (Err, false, `no end`). Nothing in the sink holds `tok-121`, and nothing holds U+FFFD: what the mask held back and the character that was not complete are dropped, and the line without its end is written up to there. The capture ends | H3, M6, V12, I5 | U |
| 86 | As 84; both pipes are closed before the clock is moved | — | The capture ends without the clock; the sleep is dropped | H1 | U |
| 87 | The capture over two scripted sources, each with a limit of 10 000 reads, and a sink that fails at its second append. The script of each source: three lines, each a read of its own; then 200 000 bytes of lines in pieces of 50 000; then the end | Run the capture and wait for its end with a bounded wait | The sink was called twice and never again. Both sources were read to their end: each returned the end once. The capture ends without an error. A capture that stops reading after the failure leaves a source short of its end, and one that waits for something that does not come runs into the bound of the wait; both fail | J3, J4, J5 | U |
| 88 | The capture with the mask of `tok-121-not-real` over two scripted sources with a limit of 100 reads. The first returns `a` + line feed + `b tok-` at its first read and an error at its second. The second returns `c` + line feed, then the end | Run the capture and wait for its end with a bounded wait | The `out` entries of the sink are `a` and `b ` with its space at the end; the `err` entry is `c`. The first source was read twice and never after its error: the stream was cut off there, so the held `tok-` is not in the sink. The second was read to its end. The capture ends without an error | O6, V12, J5 | U |
| 89 | The capture next to the stop sequence, with the recorder of 120 K6 and a scripted shell that ends when the termination signal is recorded; a deadline at T0 + 60 s. The first source is scripted: every read returns `x` + line feed; read 100 moves the clock by 60 s before it returns; a read that finds a record in the recorder returns the end; the limit is 1 000 reads, with the panic text “the termination signal after the deadline passed at read 100”. The second source is at its end from the start | Run and wait for the end with a bounded wait | The recorder holds `Terminate→Group` and nothing else. The first source was read exactly 101 times: the sequence got its turn between read 100 and read 101, although the source was readable at every moment. The run ends with `signaled 15` and the stop `timeout` | O7, Y2 | U |
| 90 | As 84, with the listener for a stop request of 120 | Report a stop request after the shell was collected | The recorder stays empty, and the deadline of the sleep stays T0 + 2 s | H4, H6 | U |
| 91 | `run_with` with an installation of listeners that fails (120 K7), a recorder, and a document with a log file in a temporary folder | Run | The result is `NotStarted` with the text of 120 R4. The log file exists and is the header. The recorder is empty | G7, J2 | U |
| 92 | `run_with` with working listeners, a recorder, a document whose log file lies in a folder that does not exist and whose command would write a file | Run | `Ok(())`. The result is `NotStarted` with the text of J1. The file of the command does not exist, and the recorder is empty | J1, J5 | U |
| 93 | The mask | Tests of the developer’s choice for its parts, one generated test against the definition as in case 10, and one of `cut_off` as in case 131 | Pass | M2, M6, M9 | U |
| 94 | The encoder | Tests of the developer’s choice for its parts; among them, that it holds at most 3 bytes of a character and at most 16 384 bytes of an entry while a stream of 100 000 bytes without a line feed is pushed, and one generated test of `cut_off` against the list of V12 | Pass | V1, V5, V12, section 3 | U |
| 95 | The capture with a scripted shell whose `try_collect` returns an error (120 E6) | Run | `WrapperError::Wait`. The sink got no append after the error | H8 | U |
| 96 | `real`: `run_wrapper` with a `ManualClock`, a document with a log file, the command `echo out; echo err >&2` | Run | `Ok(())`; the result is `exited 0`; the log has the two lines with their markers. The command ends at once and leaves nothing behind | O1, O2, XL4 | U |
| 97 | `real`: the same with a working directory that does not exist | Run | The result is `NotStarted`; the log file is the header alone | G8 | U |
| 98 | `real`: case 65 of 120, a step without a log file | Unchanged | Passes as before | 120 C2, D1 | U |
| 99 | The types | A function that asks for the traits | `LogFileError` is `Send + Sync + 'static`; `StepStart` is `Debug + Clone + Send + Sync` | 4, 4.5 | U |
| 135 | The capture with a `ManualClock` at T0 and the shell reported as collected at T0, so the bound is T0 + `LOG_DRAIN`. The first source is scripted: every read returns `x` + line feed; read 100 moves the clock by `LOG_DRAIN` before it returns; it never ends; the limit is 1 000 reads, with the panic text “the end of the capture at the bound of H3”. The second source is a pipe in memory that stays open and silent | Run the capture and wait for its end with a bounded wait | The capture ends. The first source was read exactly 100 times: no read follows the one that returned at the bound. The sink holds 99 entries, all (T0, Out, false, `x`): the bytes of read 100 are not written, and cutting the two streams off adds nothing. The clock has no pending sleep. A capture that looks at the clock only when it has nothing to read runs into the limit of the source | H3, H1, H7, D6 | U |
| 136 | The capture over two pipes in memory of 1 024 bytes each, `tokio::io::duplex(1024)`. A writer task of the test writes the 5 000 lines `e-0` to `e-4999` to the second pipe and closes it, and only then the 5 000 lines `o-0` to `o-4999` to the first, and closes it | Run both and wait for the end of the writer and of the capture with one bounded wait | Both end. The `err` entries of the sink are `e-0` to `e-4999` in order, and the `out` entries `o-0` to `o-4999` in order. No append holds more than 256 entries, which is what one read of 1 024 bytes can give, and the sink got its first append before the writer had finished. A capture that reads its first pipe to the end before it looks at the second leaves the writer waiting on a full pipe, and the bound of the wait fails the test | O3, O4, O5, O8 | U |

## Checks of the code

Made by the code reviewer.

| # | What is read | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 110 | The whole crate outside its tests | No `std::thread`, `spawn_blocking`, `spawn_local`, `tokio::spawn`. The capture is polled inside the future of `run_wrapper` | Y1, D5 | C |
| 111 | The capture | The time comes only from `clock.now()`, once per read and once for every stream that is ended or cut off; the only wait is `clock.sleep_until` for the bound of H3. After every read that returned bytes, on every path, the time of that read is compared with the bound, and no write and no read follows a read that returned at the bound or later | Y2, H3, H7 | C |
| 112 | The capture, the mask, the encoder, the file | They name no sender, no `Signal`, no `SignalTarget`. The rules K1 to K7 of 120 hold as before: one function names `send_signal`, one names `tokio::signal::unix::signal`, the `Child` of the shell is not dropped before it is collected | Y3, H4, XL1 | C |
| 113 | The capture | It takes its sources, its sink, the clock and the moment of the collection as values (Y4). One read is at most 65 536 bytes. Nothing is kept between two reads but the encoder. Between two reads of one pipe the stop sequence gets its turn: there is no inner loop that reads one pipe until it has nothing more, and no choice among ready events that takes a ready read first every time while the listeners and the clock wait | Y2, Y4, O3, O4, O7, O8 | C |
| 114 | The mask | Flat tables that are cut to their length: no list, map or table of its own per state, and no table with an entry per byte value in every state. Counted from the types of the tables, a prepared mask stays within the 64 bytes per byte of a value and the constant of M9. A match does not walk over the bytes it covers, so the work per byte does not grow with the length of a value | M9 | C |
| 115 | The file | Only `std::fs` and `std::io`. No truncation of a log, no seek, no write but at the end, no second rename, no `sync_all`, `sync_data` or `flush` to disk. The one handle of `create` is the one that appends. `LogFileError::Append` is produced by no test of any kind, because a failing append is hard to provoke on both systems, and the failing sink of unit case 87 is not a `LogFile`: this check is its only cover, so the path is read with care. A write that the system took in part is continued, and the error carries the path and the source (G4) | G1, G4, G5, G10, Y5 | C |
| 116 | The start of the shell | For a step with a log file: two pipes and `/dev/null` for standard input; for a step without one: three times `/dev/null`, as before. The pipes and the log file are opened through `std` and Tokio and nothing changes how a started program inherits them. Case 134 looks at the descriptors 3 to 9 of a step; this check is the cover for every descriptor above 9 | O1, O2, Y7 | C |
| 117 | Every `log::` line and every error of the crate | None holds a value to mask, a value of the environment, the command, or a byte of the output. No `{:?}` of the document or of the environment | I1, I4, Y8, 120 S13 | C |
| 118 | The order in `run_with` | Input, listeners, creation of the log, `started_at`, shell; the result is written after the capture has ended and the log is closed | G6, G7, H5 | C |
| 119 | The crate, its manifest, `Cargo.lock` | No `unsafe`, no `cfg(target_os)`, neither of the texts `unsafe_code` and `target_os` under `src`, nothing of the system beyond `std` and Tokio, no new dependency, no new feature, `Cargo.lock` unchanged | Y6, section 9 | C |
| 120 | The diff of the branch against main | No line of `tests/acceptance/src/**`, `tests/acceptance/tests/wrapper_run/**`, `tests/acceptance/Cargo.toml` or `crates/pero/**` is changed. No unit test of 120 was removed | 8.5, section 9 | C |
| 121 | The tests of this task | They keep section 7: no signal, no `kill`, no test command without an end, no command that writes more to a stream than XL3 allows, no child outside the launcher but the one of case 134 (XL11), no value that could be real, the pure target names no launcher. A unit test of the capture has sources and waits with a bound, as “Unit tests” says (XL4) | XL1 to XL11 | C |
| 137 | The documentation at the head of `crates/pero-wrapper/src/lib.rs` | It says who uses `Mask`, `MaskStream`, `LogEncoder` and `LogFile`: in the first version the wrapper process alone. The daemon calls none of them and writes no log file, because a log has one writer | Y9, D17 | C |
| 138 | Every call of `LogEncoder::end` and of `LogEncoder::cut_off` in the crate outside its tests | `end` is called for a stream only after a read from its pipe has returned no bytes. Where the wrapper stops reading a stream for another reason, which is the bound of H3 and a read that failed, the call is `cut_off` | O6, H3, D19 | C |

## Integration

Run by the developer and by the integration tester, in this order, each with its output sent to a file under `target/` (XL8).

| # | Command | Expected | Checks | Kind |
| --- | --- | --- | --- | --- |
| 122 | `cargo test -p pero-wrapper --lib -- --skip real::` and `cargo test -p pero-acceptance --test wrapper_logs_pure` | Green. These two are run first, and they are the only tests that are run on a tree with unfinished code | XL2, 120 X7 | I |
| 123 | `cargo test -p pero-wrapper` | Green, `real::` included | all U | I |
| 124 | `cargo test -p pero-acceptance --test wrapper_logs`, then `--test wrapper_run` and `--test skeleton` | Green. The frozen tests of 120 and of 020 pass unchanged | all A, 8.5 | I |
| 125 | After each of 123, 124 and 127, and after 30 seconds: `pgrep -fl "pero wrapper"`, `pgrep -fl "pero daemon"`, `pgrep -fl pero_wrapper-`, `pgrep -fl wrapper_logs-`; and for every wrapper that the first look finds, `pgrep -P <the id of that wrapper>` | Nothing that the session started. A process that is left is written down with its id, the shell of a wrapper with the id of that wrapper, and is not signalled | XL7, 120 X9 | I |
| 126 | `git diff --exit-code main -- tests/acceptance/src tests/acceptance/tests/wrapper_run tests/acceptance/Cargo.toml crates/pero Cargo.lock` | No difference | 8.5, section 9 | I |
| 127 | `cargo test -p pero-acceptance --test wrapper_logs` ten times in a row, with the look of 125 after every run that failed | Ten times green. A case that fails once and then passes is recorded as flaky, with its number | cases 54, 58, 66, 68, 134 | I |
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
| O2 | 96, 116, 134 |
| O3 | 53, 58, 64, 65, 113, 136 |
| O4 | 51, 53, 54, 58, 61, 83, 113, 136 |
| O5 | 53, 54, 58, 83, 136 |
| O6 | 51, 55, 60, 83, 88, 138 |
| O7 | 63, 64, 65, 69, 89, 113 |
| O8 | 113, 136 |
| V1 | 20, 21, 33, 57, 94, 133 |
| V2 | 15, 27, 31, 33, 133 |
| V3 | 14, 19, 33 |
| V4 | 14, 18, 22, 23, 24, 25, 27, 33, 56 |
| V5 | 15, 16, 22, 23, 25, 31, 62, 94 |
| V6 | 14, 15, 16, 23, 32, 54 |
| V7 | 15, 16, 20, 25, 26, 30, 55 |
| V8 | 21, 33 |
| V9 | 17, 34, 132 |
| V10 | 18, 132 |
| V11 | 33, 44 |
| V12 | 85, 88, 94, 132 |
| M1 | 2, 8, 9 |
| M2 | 1, 2, 10, 11, 12, 93 |
| M3 | 2 |
| M4 | 1, 3, 4, 10, 12, 28 |
| M5 | 5, 6, 8, 10, 12, 31, 62, 131 |
| M6 | 5, 7, 30, 85, 93, 130, 131, 132 |
| M7 | 5, 130 |
| M8 | 11 |
| M9 | 12, 93, 114 |
| M10 | 10, 33, 130 |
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
| H1 | 63, 65, 67, 83, 86, 135 |
| H2 | 67 |
| H3 | 67, 68, 84, 85, 111, 135, 138 |
| H4 | 68, 90, 112 |
| H5 | 60, 63, 68, 74, 118 |
| H6 | 90 |
| H7 | 84, 111, 135 |
| H8 | 95 |
| J1 | 71, 92 |
| J2 | 91 |
| J3 | 87 |
| J4 | 87 |
| J5 | 71, 87, 88, 92 |
| I1 | 117 |
| I2 | 45 |
| I3 | 13, 35 |
| I4 | 117 |
| I5 | 27, 28, 29, 61, 62, 85, 132, 133 |
| Y1 to Y8 | 110 to 119, 129, 134 |
| Y9 | 137 |
| XL1 to XL11 | 121, 122, 125, 134 |
| 4.7, the exits of the wrapper | 51, 66, 71 |
| 8.5, the frozen tests | 120, 124, 126 |
| The tests that 015 asks of the writer for F6.8 | 27, 28, 29, 30, 133 |
| D19, the two ends of a stream | 85, 88, 130, 131, 132, 138 |
| 015 F7.1, F7.2, in this task’s part | 36, 38, 39 |

The three tests that the design review 2 of 015 (finding 2) asks of the writer for a drop of the middle belong to 123: this task drops nothing.
