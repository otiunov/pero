Verdict: approved

# 015-contracts-log: code review 1

Reviewed: the whole change of the branch at commit 3ea305a, `git diff main...HEAD` (main is 5e4c55b): the module `crates/pero-contracts/src/step_log/`, the four lines in `crates/pero-contracts/src/lib.rs`, the task folder and the frozen acceptance tests, against `spec.md`, `test-cases.md`, `docs/concept.md` (“Investigation commands”, “State files”, “Logs”, “Secrets”) and `CLAUDE.md`.

Findings: P0 none, P1 none, P2 none, P3 one (finding 1).

## Findings

### 1. P3: two things the module documentation leaves out

- File: `crates/pero-contracts/src/step_log/mod.rs`, lines 88 to 92 and 104 to 110.
- Specification: X3, F7.4, F8.1, section 5.9 (step 3), F7.1. Test case 62.

X3 is met: the documentation gives the file format and, in short, the rules of F6, F7 and F8.1. Two points are missing from the short form, and a reader of the crate documentation alone would not learn them:

- The rule of F7.4 that the replaced file is never written again, and that from the rename on the writer appends to the new file. The last sentence of F8.1, “a handle that is opened after the reading through another has ended shows the same version or a later one”, rests on it.
- The reading procedure is given without its condition. Section 5.9 says that the start offset is inside the file and is `header_len` or follows a line feed only for a position that F3 allows. For any other position, for example one of another attempt, decoding would start inside a line, and a text that looks like an entry (W2 allows it) would be returned as one. One sentence would do: check the offset before decoding.

Nothing in the code depends on either. Both are one sentence each.

## The check

| Command | Result |
| --- | --- |
| `scripts/check.sh` | Ends with “all checks passed”, exit code 0. Rust tests: 207 passed, 0 failed, 0 ignored: 92 in `contracts_foundation`, 57 in `contracts_step_log`, 58 unit tests of `pero-contracts`, 10 of them in `step_log` |
| `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings` | Finished without a warning, exit code 0 |
| `cargo test -p pero-contracts --locked` | 58 passed, 0 failed |
| Case 61: `cargo test -p pero-contracts --lib -- case_57_ case_58_ case_59_ case_60_` | 4 passed, 54 filtered out, all four under `step_log::tests` |
| `cargo rustdoc -p pero-contracts --locked --offline -- -W missing_docs -W rustdoc::broken_intra_doc_links -W rustdoc::private_intra_doc_links` | No warning: every public item has a documentation comment, and every link in the new documentation resolves |

## The points that were asked

### Frozen tests, manifests, `src/lib.rs`

- `git diff --exit-code 5c1774f HEAD -- tests/acceptance/` shows nothing. Compared with main the branch changes, under `tests/acceptance/`, exactly the thirteen files of `tests/acceptance/tests/contracts_step_log/`.
- `git diff --name-only main...HEAD` (case 66): `crates/pero-contracts/src/lib.rs`, six files under `crates/pero-contracts/src/step_log/`, `docs/open-questions.md`, the task folder and the thirteen test files. No `Cargo.toml` and not `Cargo.lock`.
- `src/lib.rs` (case 65, X2): four added lines and no removed or changed line, the three documentation lines after “and changes nothing else.” and `pub mod step_log;` between `state` and `time`, word for word as section 3 gives them.
- The developer's commit 3ea305a touches only the crate and `notes.md`. `docs/open-questions.md` gained only the section of this task, written in design.

### No input or output (G3, cases 2 and 63)

The module uses `std::fmt`, `std::str`, `std::borrow::Cow`, `serde`, `schemars`, `thiserror` and, from the crate, `Timestamp`, `FormatVersion`, `FormatVersionError` and the three helpers of `time.rs` that section 8 names. It has no `std::fs`, `std::io`, `std::env`, no clock and no Tokio, names no file and no folder, and uses nothing of `workflow`, `state` or `api`. The submodules are private, the public names are exactly those of section 5, and the crate root re-exports none of them. The only markers are `out`, `err` and `gap`, and the only member of the header is `gap`.

### Kind U

Each test is its case, row by row. All four are in `crates/pero-contracts/src/step_log/tests.rs`.

| Case | Test | Compared with the row |
| --- | --- | --- |
| 57 | `case_57_the_map_counts_the_digits_of_a_note_as_encode_writes_them` | All 400 pairs, the note at `2026-12-10T03:07:40Z` with `10^(b-1)` and `10^(l-1)`; `n == 43 + b + l` from the encoded bytes; `with_gap(18, pos(45), &note)`; `offset_of(pos(45 + bytes)) == 63 + n`, `position_of(63 + n) == pos(45 + bytes)`, `position_of(63 + n - 1) == pos(45)`. As the row says |
| 58 | `case_58_every_beginning_of_a_line_and_of_a_header_is_read_as_what_it_is` | Every beginning of the line of e1 (0 to 44) and of g3 (0 to 45), with the exact `Prefix { start }`, the exact text of the `Ok` line, the exact `Gap { text }` and `Ok(g3)`; every beginning of both headers is `Malformed`, the whole header is `Ok` with its length. As the row says |
| 59 | `case_59_a_changed_byte_of_the_prefix_is_reported_and_one_of_the_text_is_kept` | The line of e2, checked to be 51 bytes; indexes 0 to 28 with `x`, a line feed and `FF`, with the index in `LineFeed` and `NotUtf8`; indexes 29 to 50 with `x` give `Ok(LogEntry::Line(_))`. As the row says |
| 60 | `case_60_whatever_decode_accepts_encodes_back_to_the_same_bytes` | The four lines and the two headers of the row, every index and every byte value; an accepted line encodes to itself and a line feed, more than 1000 are accepted; an accepted header encodes to `changed[..len]`. As the row says |

### Design review 2, finding 1: a note of 0 bytes or 0 lines

`LogMap::with_gap` (`map.rs`, lines 45 to 57) takes the length of the note as `43 + decimal_digits(bytes) + decimal_digits(lines)`, with saturating sums. `decimal_digits` (lines 106 to 114) divides by 10 in a loop and starts at one digit: it gives 1 for 0 and 20 for `u64::MAX`, the loop runs at most 19 times, and nothing in it can overflow or panic. There is no `ilog10`. The unit test `a_map_takes_a_note_of_zero_bytes_or_zero_lines` is a real test of it: for the notes (0, 0), (0, 3) and (86, 0) it checks the values on both sides of the note against the length that M3 gives for one digit, accepts either offset for the position of the note as M2 allows, and calls both functions at the extremes of `header_len` and of the position. The probe of this review ran the same with `bytes` and `lines` equal to 0 across a grid of 3 888 maps, in a build with overflow checks: no panic.

### Beyond the listed cases

A scratch package under `target/review-015/probe/` compares the real module with a second decoder for lines, headers and positions, written for this review from sections 5 and 6 with its own reading of the time. All of it passes.

- Lines: 1 879 214 inputs, both decoders agree on every one, in the value and in every member of every error. The inputs are every byte value at every index of ten lines, every beginning and every end of them, two changed bytes in the first 31, and 600 000 random edits (replace, insert, delete, repeat), with bytes that are not UTF-8, line feeds, carriage returns and characters cut in half. 38 509 were accepted, and each encodes back to itself and a line feed (R2). An accepted note is never longer than `MAX_GAP_LEN - 1`.
- Dates: every day number 0 to 32 of every month number 0 to 13 in eleven years, with six times of day each: agreement on all, 8 766 accepted.
- The limit: a text of exactly 16 384 bytes that ends in a character of one, two, three and four bytes is written and read back, for both streams, continued and not; one byte more is `TextTooLong` and leaves `out` as it was; the line of 16 414 bytes is `TooLong`, also when its last byte is a line feed; a longest line cut inside its last character is `NotUtf8` with the right index. A line of 90 000 bytes of mixed characters, cut on character boundaries into six entries with `+`, joins back to itself.
- Headers: 1 240 484 inputs, agreement on all, 254 048 accepted, each of 11 to 36 bytes and encoding back to the bytes read (H2). Every proper beginning of a header of version 1 is `Malformed`: a file without its header or with half of it is never read as one. Versions and `gap=` numbers of 1 to 45 digits behave as H3 says.
- Positions: 300 000 texts, agreement on all; JSON through a string, a `serde_json::Value` and a reader, inside an internally tagged enum and next to a flattened `LogEntry`.
- The map: 33 074 values equal the tables of M2 computed in whole numbers that cannot overflow, with M5 both ways, for header lengths, positions and sizes up to `u64::MAX`. Where a sum does not fit (53 468 values) nothing panics and neither function ever decreases.
- Files: a writer that keeps F6 and F7 made 40 logs of 400 steps, with 1 185 drops that start anywhere and then grow at either end, the whole tail and entries of the head included, entries of the longest text, and files that end in half an entry. 1 100 740 runs of the procedure of section 5.9 on the real functions: every answer is what F3 says, every position carried from an earlier version is accepted by every later one (F8.2), and five followers per log get every line once, never go back, and get the note exactly when lines were left out (F8.3).
- The schema that `schemars` writes for `LogEntry` accepts what the type writes and refuses what it refuses, checked with `jsonschema`.

Panics and overflow, by reading: outside tests there is no `unwrap`, `expect`, `panic`, index or range slicing. What is left is four `unwrap_or` (`header.rs` 65, 72, 73; `map.rs` 102), one `split_at` whose index comes from `position` or `len` of the same slice (`header.rs` 66), one subtraction `byte - b'0'` after `is_ascii_digit` (`mod.rs` 170), and `digits += 1` at most 19 times (`map.rs` 110). Every other sum and difference is `checked_`, `saturating_` or a `get`.

### F6.8, F7, F8 and the documentation (X3, case 62)

The module documentation has the grammar and the layout table of section 5.1, the definition of a position, and three sections of rules. All eight rules of F6 are there, F6.8 among them with the four borders, the order (mask the stream, then cut) and the bound on what is held back. F7.1 to F7.5 are there, with the file that has no header yet. F8.1 is there, one handle for one request, with F8.2. Finding 1 names the two sentences that are missing. Every public item, every field and every variant has a comment that says what it means, and the comments of section 5 are kept. Everything is in English.

### The developer's decisions

| Decision | Sound | Against a statement |
| --- | --- | --- |
| Equality of `LogMap` ignores `lines` beyond its number of digits | Yes. `lines` enters the arithmetic only through the length of the note, so two equal maps give the same answer for every argument (checked for `lines` 2 and 3, equal, and 2 and 10, not equal). A later drop always changes `bytes`, so maps of two versions with different notes still differ | No. M3 asks that the time plays no part and that a map with a note differs from one without; case 37 passes |
| The functions of `LogMap` are not `const` | Yes | No. Section 5.8 says “may” |
| `a + d` saturates, and the rows of M2 are applied to the saturated value | Yes. It is M4 read word for word. It shows at one argument only: for the position `u64::MAX` when `a + d` is above `u64::MAX`, `offset_of` gives the offset after the note where the table in whole numbers gives the offset of the note (116 of 9 072 probed values, none elsewhere); `position_of(u64::MAX)` does the same when `h + a + n` does not fit. No file reaches either, and both functions stay non-decreasing | No. Case 38 passes; no case pins this argument |
| For a note of 0 bytes, `offset_of` of its position is the offset of the note | Yes | No. M2 leaves it open |
| `append` drops the `fmt::Result` | Yes. The sink cannot fail, and the values written are a timestamp, a marker and whole numbers. All checks of W3 and W7 run before the first byte, so `out` is untouched after an error. One call takes about 125 ns for a text of 80 bytes, with no allocation of its own | No |
| A version that is 0, has a leading zero or is above 4294967295 is `Malformed`; above 1 it is `Unsupported` once a space or a line feed follows | Yes | No. It is H3, and the second decoder agrees on every input |
| Documentation comments on the fields of the errors | Yes | No. X3 asks for them |

## Statement by statement

- G1 to G3, S1 and S2, P1 to P5, W1 to W8, R1 to R7, H1 to H6, M1 to M5, F1 to F5, F8.2 and F8.3, J1 to J5, K1 to K5: read in the code, covered by the 57 acceptance tests and the four unit tests, and confirmed by the probe where it goes further. The orders of the checks in `encode_line`, `LogEntry::decode` and `LogHeader::decode` are those of W3, R3 and H3. The texts of all four errors are those of sections 5.4 to 5.7, and `LogEncodeError` holds numbers only.
- F6, F7 and F8.1 are rules for 121 and 112; here they are documentation, see above.
- X1, X2, X3: see “The check”, “Frozen tests, manifests, `src/lib.rs`” and finding 1.
- `CLAUDE.md`: typed errors with `thiserror`, not `#[non_exhaustive]`, messages in lower case without a full stop; `deny_unknown_fields` on `LogLine` and `LogGap`; `Timestamp` and `FormatVersion` where a base type exists; no new dependency; no printing; nothing reads the time; the unit tests use no files, no network and no clock.
- No behaviour was found that the specification does not ask for.

## Scratch files

`target/review-015/` in the worktree: `check.log`, `probe-output.txt` and the package `probe/` (`Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `src/lib.rs`, `tests/probe.rs`, `tests/saturation.rs`, `tests/speed.rs`). `target/` is ignored by git. The build output of the probe was removed with `cargo clean` inside it; the sources go with a `cargo clean` at the root of the worktree. Nothing needs `rm`.

To run the probe again: `cargo test --offline --release` in `target/review-015/probe/`.
