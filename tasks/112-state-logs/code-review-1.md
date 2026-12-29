Verdict: approved

# Code review 1 of 112-state-logs

Reviewed: the local diff `git diff origin/main...HEAD` of the branch `task/112-state-logs` at `5d15ba4` (code `67755cc`; `origin/main`, `main` and the merge base are `9e0a27d`), on macOS. Nothing ran on Linux.

No P0, P1 or P2 finding. Three P3 findings for the backlog. The three P3 findings that design review 2 left open (9 (d), 10 and 11) are untouched by the code and stay in the backlog.

## Findings

### P3, for the backlog

**1. P3. No test holds a note of the greatest length.**

- Where: `crates/pero-state/src/file/logs.rs`, line 206 (`[0_u8; MAX_GAP_LEN + 1]`); `crates/pero-state/src/file/logs/tests.rs` and `tests/acceptance/tests/state_logs/` have no note of 83 bytes.
- Against: FI6 (“a line feed is among the at most 83 bytes from `N` on that the file holds”); SC1 (“36 + 84 + 1 bytes”).
- What is wrong: a note with `bytes` and `lines` of 20 digits is 82 bytes and 83 with its line feed, and no unit test and no frozen test has one. Seeded fault R07 (the read of the note is one byte short, so such a note is refused with `NoNote`) passes 89 of 89 unit tests and 67 of 67 frozen tests.
- The code is right: by reading, and by my comparison after I added such notes to it (seeds 15 and 16 below: no difference in 990 041 calls; the build with R07 seeded gives 315 differences on the first 400 files of seed 15).
- What resolves it: one row in a unit test with the note `… gap bytes=18446744073709551615 lines=18446744073709551615` at its place, and the same note with one more digit, which is no note.

**2. P3. Nothing but reading holds that the log is read off the calling thread.**

- Where: `crates/pero-state/src/file/logs.rs`, lines 669 to 671; `crates/pero-state/src/file/logs/tests.rs`, line 1036 (case 82).
- Against: TH1; `CLAUDE.md`, “Async runtime” (“Work that blocks for long, such as reading a large log, goes to `tokio::task::spawn_blocking`”).
- What is wrong: seeded fault R45 (the reading function is called in place, without `off_thread`) passes every unit test and every frozen test, because TH4 makes the results equal. Case 91, of kind R, is the only check, and it holds today. A later change that loses the hand-over would keep 2 334 tests green and block the one thread of the daemon for up to 0.7 s a call (measured below).
- What resolves it: in case 82, after the call on the runtime, `store.io.calls()` is 1: the task has file helpers of its own (TH1), so the helpers of the store count the read of the step state and nothing else. That needs no time and no thread identity.

**3. P3. Private types that hold the search text and bytes of a log derive `Debug`.**

- Where: `crates/pero-state/src/file/logs.rs`, lines 48 (`Search`, which holds the search text), 96 (`Ask`, which holds `Search`) and 240 (`Partial`, which holds bytes of a line).
- Against: GA7 and decision D11 (“nothing holds the search text”); `docs/open-questions.md`, `## 112-state-logs`, “Passed on to 151: the search text may be a value that must not be logged”.
- What is wrong: nothing formats these values today, and no error and no field of `LogRead` holds them, so GA7 holds. The derive is not needed for that, and it lets a later `{:?}` in a log line or a panic message write the search text or a part of a line without any other change.
- What resolves it: drop the three derives, or write `Debug` for `Search` by hand so that it shows no text. The crate and its tests build and pass the linter with `-D warnings` without the three derives (tried and restored).

## The eleven points

**1. Sections 6 and 7 against `logs.rs`, and the reference reader.** No finding.

By reading, statement by statement: the order of one call is the one of section 6 (the step state and the choice of the attempt on the calling thread; then the look, the one open, the header, the note, the byte before `after`, the pieces). Pieces are at most 65 536 bytes (`PIECE`, `piece_buffer`); the tail scans from `W0 = max(H, S − L)`, the read forwards to `W = min(S, start + L)`. `cut` is `!refused && scan_start > header_len` for the tail (TL5) and `true` only in the branch of FW5 forwards. `next` and `more` in every exit: tail `position_of(E)` and `false` (TL4), with `position_of(H)` when the scan from `H` holds no line feed (TL1); forwards the position of the refused line and `true` (FW3), the offset after the last line and `false` when `W` is `S` (FW4), the same offset and `true` with `cut` when a line was within the scan (FW5), `NoLineEnd` otherwise. The examining is step 8 in its order: the note by its offset, the length, the search on the bytes from 29 on, the decoding; a second note and every refusal of `decode` are damaged; `count` saturates and `first` is the least position. The attempt is the last element with the number, or the last element (AT2); `ended` is that of the chosen element (AT3). The kinds: look without following a link, then the kind of the opened handle (FI1, FI2).

The reference reader is my own, written from sections 6 and 7 on the whole bytes of a file (`target/cr1-112/probe/src/reference.rs`); of the product it uses only `LogHeader::decode`, `LogEntry::decode`, `LogMap` and `LogBudget` of the contracts. The search of the reference compares at every offset. The comparison goes through `LogStore::read_log` on real files, every seventh request also on a `LocalRuntime`, every eleventh against a missing log (running and ended). Generated: headers good, partial, wrong and newer; notes at their place, one byte off, beyond the file, of the greatest length and one byte longer; lines with texts of 0, 1, 16 383 and 16 384 bytes, lines of 16 414, 16 415, about 65 536 and 70 000 to 140 000 bytes, lines of fewer than 29 bytes, of 28, empty lines, lines that are not UTF-8, second notes, wrong times and markers; a fragment, a file cut inside its last line, no bytes; lines placed to the byte against the end of a piece from the start and from the end; positions at and around every kind of line start, at the end, past the end, `u64::MAX`, inside the gap; searches with texts of 16 384 and 16 385 bytes and with runs taken from the file; limits 1, 1 000, 5 000 and `u32::MAX`.

| Run | Files | Calls compared | Walks | Differences |
| --- | --- | --- | --- | --- |
| The committed build (bound 64 MiB), seeds 11 to 14 | 10 000 (1.89 GB) | 1 945 471 | 42 950 | 0 |
| The committed build, seeds 15 and 16, with notes of the greatest length | 5 000 (1.00 GB) | 990 041 | 20 525 | 0 in the calls; 109 walks, see below |
| Builds with the bound seeded to 100 000, 65 536, 65 537, 30 000 and 1 000, one at a time | 7 500 (1.43 GB) | 1 745 893 | 32 125 | 0 |
| The committed build on sparse files above 64 MiB, lines placed 2 bytes around `W` and `W0` | 1 200 (80 GB by size) | 12 000 | | 0 |

In all 4 693 405 calls the product gave what the reference gave: the entries, `next`, `more`, `cut`, `ended`, `attempt`, `damaged.count`, `damaged.first`, or the same error with the same fields. Outcomes that were met include `NoLog`, `NoNote`, `NotALog`, `NotAPosition`, `Unsupported`, `NoLineEnd` (44 019 times with the small bounds, 7 on the sparse files) and cut reads with and without damaged lines.

The 109 walks that differ are no difference between the product and the reference: they are 54 files whose note has `bytes` 18446744073709551615. `LogMap` saturates, the lines after the note share one position, and a walk that follows `next` does not move or meets a line twice. That is assumption A8 word for word; every one of the 109 names that number, and the single calls of those files agree with the reference.

**2. The search.** No finding.

- Across the end of a piece (SR2): a line is joined before it is examined (`Partial`, `Examining::line`), so the search sees one line. Held by unit case 81 and by the placed files of the comparison; seeded fault R47 (the two parts joined in the wrong order) fails 5 unit tests and 5 frozen tests.
- The runs of valid UTF-8 (SR9): `holds` goes over `utf8_chunks()` and calls `str::contains` on each run that is at least as long as the text. It does not compare at every offset. A text above 16 384 bytes becomes `Search::InNoLine` on the calling thread, is not copied and is compared with no line.
- The cost, one call on a file of 11 + 67 108 864 bytes, release build, best of three, the machine under a load of about 14 (reported, not asserted): 0.02 to 0.16 s for rows of 1 000 bytes and for entries of 16 384 bytes with the search texts that are hard for a naive search (8 192 `a` and one `b`: 0.16 s; 16 383 `a` and one `b`: 0.04 s); 0.04 to 0.31 s for runs of 1 to 4 096 valid bytes between bytes that are not UTF-8 (the worst: runs of 64 bytes and a text of 63, 0.31 s); a text of 16 385 or of 1 048 576 bytes: 0.02 s. Without a search the worst shape is not a search at all: 64 MiB of lines of one byte, 33 554 432 damaged lines, 0.68 s; empty lines 0.47 s. Nothing grows faster than the bytes read. I found no input within the bound that costs more.
- A masked value: `crates/pero-wrapper/src/encoder.rs` masks the text of a stream as one run of bytes before it is cut into lines, so the file holds `***`, and the store searches the bytes of the file and adds nothing (SR8). A search for the value finds nothing; frozen case 51 holds it with the wrapper's own `LogFile`, `LogEncoder` and `Mask`. The search text is in no error (frozen case 52) and is not logged; see finding 3 for the derive.

**3. Memory, BD1 and BD2.** No finding.

Every allocation that grows with the input, and its bound: the buffer of the pieces, 65 536 bytes, once per scan; `Partial::bytes`, at most 16 413 bytes (a longer line drops them at once and keeps only its length); the joined line of `Examining::line`, at most 16 413 bytes, only for a line across two pieces; the copy of the search text, at most 16 384 bytes; the entries of the answer, which `LogBudget` bounds; the path strings and the clone of `RunRef`; the step state, which the calling thread holds until the call returns and BD2 does not list (it is small). The header, the note and the byte before `after` are arrays of 36, 84 and 1 bytes.

Measured with a counting allocator in the scratch crate (no unsafe code in the tree), the peak of the heap of one call above what was in use before it, on files of 72 MB, outside a runtime and on one:

| Request | Peak, bytes | Of that the answer |
| --- | --- | --- |
| Tail or from 0, default limits, rows of 1 000 bytes | 273 870 | 206 288 |
| Tail or from 0, limits 1 000 and 1 048 576, rows of 1 000 bytes | 1 086 734 | 1 019 152 |
| The same on entries of 16 414 bytes | 1 149 169 | 1 035 264 |
| Search for a text that is nowhere, 64 MiB read | 68 606 (99 432 on entries of 16 414 bytes) | 0 |
| Search text of 16 384 bytes | 115 812 | 0 |
| Search text of 1 048 576 bytes | 99 428 | 0 |
| 64 MiB of lines of one byte; one line of 72 MB | 66 628; 66 795 | 0 |

The largest single allocation was 65 536 bytes in every row. The greatest peak, 1 149 169 bytes, is under 2 MiB (BD2). BD1 by reading: the tail stops in the piece that holds the start of the refused line, so its pieces hold the entries, the fragment, that line and at most one piece more; unit case 69 counts the operations.

**4. Arithmetic, types and a file that changes.** No finding.

- `logs.rs` has no `+`, `-`, `*` and no `as` outside the constant `MAX_GAP_LEN + 1`. Offsets are `u64` with `saturating_add`, `saturating_sub`, `checked_add` and `checked_sub`; the two conversions are `wide` (`usize` to `u64`, exact on 64 bits) and `narrow` (`u64` to `usize`, which takes the least of the value and a bound it is given and so cannot truncate silently: each use passes the size of the buffer it fills). There is no index and no slice by range: only `get`, `get_mut`, `split_first`, `splice(0..0, ..)` and `concat`. Both loops end: the end of a piece moves strictly towards the border of the scan, and `from` and `upto` move strictly inside a piece. `io.rs`: the new helpers compute nothing; `self.calls.get() + 1` is under `cfg(test)` and older than this task.
- The comparison ran in a build with overflow checks on, and no call panicked in 4.7 million.
- A file that grows: the size `S` is taken once, from the opened handle, and every read is inside the first `S` bytes of that handle (VR1, VR2; unit case 75).
- A file that is replaced by a rename, or removed (`pero prune` later): the handle keeps the file that was opened; the answer is of that version in every field (VR3; unit cases 72 to 74).
- A file that is made shorter: `read_exact_at` fails with `UnexpectedEof`, which is `Storage(StorageError::Read)` (VR4; unit case 76; seeded fault R31 fails it).
- A position past the end, `u64::MAX` included: `NotAPosition` without a read of a piece (ER3). A position at `S` inside a fragment: `NotAPosition`, because the byte before it is no line feed (FW1).
- One open and one version per call (B19 of 013): one call of `Io::open` in `logs.rs`, and the path is used for the look, the open and the errors alone.

**5. The kinds of files and links.** No finding.

Run as an ordinary user, every call on a thread that a guard watched, for an attempt that runs and one that ended (`target/cr1-112/kinds-1.txt`):

| At the place of the log | Result |
| --- | --- |
| A named pipe, a folder, a socket, a link to a log outside the data root, a link to nothing, a link to itself, a link to `/dev/null` | `NotAFile { path }`, in at most 3 ms |
| A log without read permission | `Storage(StorageError::Read { path, source })`, “Permission denied” |
| The step folder without any permission | `State(..)`: the step state cannot be read |
| The step folder as a link, `state.json` as a link | followed, the log is read (A5, decision D12) |
| A file whose header holds a marked text | `NotALog { path }`, without the text |

No call failed to return, and no error held the marked text or a line of a log.

Is the open one that does not wait? No, and the specification does not say it is. The open is `std::fs::File::open`, and I confirmed that it waits on a named pipe without a writer (3 s without returning, then at once when a writer opened the pipe; `target/cr1-112/pipe-1.txt`). What keeps a pipe from being opened is the look before it, `std::fs::symlink_metadata`, which never waits and follows no link; it is the same call on both systems, with no `unsafe` and nothing of `pero-platform`. Frozen case 26 (d) holds exactly that. A pipe that is put there between the look and the open would hold a blocking thread: that is assumption A6 and the proposed task 115, and it needs the open of 135.

**6. The blocking thread.** No finding in this task; one note for 300.

- A future that is dropped leaves its task to run to its end, at most the reads of SC1 (64 MiB); TH3, N15 and the comment of `blocking.rs` say so. The closure owns the path and `Ask` and holds nothing of the store or the request.
- Dropped calls do pile up threads, up to the cap of the runtime: 8 calls polled once and dropped gave 8 more threads; 600 gave 513 threads, which is Tokio's default of 512 blocking threads, and the rest waited in the queue. A tail right after the 600 took 0.12 s instead of 0.001 s. All tasks ended by themselves; the drop of the runtime waited 0.88 s for them. N15 names this bound and the two settings of the builder. **For the main session:** 300-assembly has to set `max_blocking_threads`: the default lets a burst of log requests hold 512 threads, each with its stack and up to 1.1 MB of heap.
- No `Send` bound was added to anything public. `LogStore::read_log` is an `async fn` without a bound; the bounds of `off_thread` are those of 114 and are private to the crate.

**7. The test hooks in `io.rs`.** No finding.

- `Action`, its `Debug`, `Fault`, the three members of `Io`, `set_fault`, `calls`, `before`, `fails` and every call of `fails` are under `#[cfg(test)]`.
- The release build of the crate (`libpero_state-*.rlib` of the scratch build): of 3 724 symbols none names `set_fault`, `Fault`, `Action`, `before`, `calls` or `fails`, and its strings do not hold “the test made the file operation”. `Io` has no member there.
- The code paths of 110, 111 and 114: the only change outside the new helpers is that `each_entry` calls `entry_name`, which is `to_string_lossy` as before. `state_runs` 76, `state_workflows` 95 and `state_history` 62 pass, and the 64 older unit tests pass.
- “The action counts from the moment it is given”: `Fault` is documented as “counted from 1, from the moment the fault is set”, and L4 says the action is “counted as the failure switch counts”. `before` sets the count to 0 as `set_fault` does and leaves the switch. The 51 uses of `set_fault` and the 7 of `calls()` that the tests of main have are unchanged and pass; the branch adds 2 and 4. The three uses of `before` each read the count afterwards, and the helper `acting` fails a test whose operation `n` was never made.

**8. The readings.** All follow from the specification; none is open.

- (a) A missing log of an ended attempt with `after` not 0 is `NoLog`. FI3 says that after the attempt has ended the call fails with `NoLog`; FI4 speaks of the empty log, which this is not. Follows.
- (b) A line of fewer than 29 bytes under a search is passed over. Step 3 searches the bytes from the offset 29 on; there are none, so the line does not hold the text, is not decoded and is not counted (DL4, A12). Frozen case 54 expects it. Follows.
- (c) The action counts from when it is given. See point 7. Follows from L4.
- The note is offered from the read of step 6 and not decoded again: step 1 of the examining names the note by its offset. Follows.
- TL2 by its letter, a line that starts exactly at `W0` is outside the scan: the line feed before it is at `W0 − 1`. My reference read TL2 the same way, and the sparse files placed lines 2 bytes around `W0` without a difference. Follows.
- `NoLineEnd` keeps 67108864 in its message: section 5.3 gives the message as a text. Follows.
- The open is one operation with two calls of the system, both `StorageError::Read`: L4 (“takes its kind and its size from the opened handle … one file operation”). Follows.
- The test of case 85 lives in `io.rs`: the function is private to that file, and section 11 lets the task change the file. Follows.

**9. The changed tests of 114.** Closed as that review asked.

- Finding 1: `a_document_that_is_gone_at_the_read_is_taken_as_nothing_there` now has the document at the look and removes it directly before the read, once through `listed_document` (2 operations) and once through `examine_history` (3). Seeded fault R35, which is M12 of that review (the branch returns `NotAFile`), now fails the test.
- Finding 2 (a): case 53 panics on Linux when the file system refuses the name, and elsewhere writes its line with `writeln!` to `std::io::stderr()`; the line is in the output of `scripts/check.sh` without `--nocapture` (`target/cr1-112/check.log`, line 2423). On the runner: the test makes its folder with `tempfile`, below `/tmp`, which on `ubuntu-latest` is on the ext4 root volume, and ext4 takes any name without `/` and a zero byte. So the condition of the panic is not real there, by what is known of that runner; I could not run it. The body of the test after that branch is unchanged from main, whose Linux check is green.
- Finding 2 (b): `each_entry` calls `entry_name` (by reading, `io.rs` line 320), and the unit test of case 85 hands it `FF 78` and `2E FF`; seeded fault R36 fails it. What `each_entry` itself does with such a name is still held by case 53 alone, so on Linux alone: seeded fault R34, which is M13 of that review (`each_entry` leaves such an entry out), passes 89 unit tests and 62 tests of `state_history` on the Mac. That is what section 10, item 2 says (“The first verdict of case 53 itself is still the Linux check of the pull request”), so it is no finding; see “What I could not check”.
- Finding 3: `the_page_is_the_same_on_a_runtime_and_outside_one` builds its runtime with `build_local`.
- The diff of `history/tests.rs` touches these three tests and one import, and nothing else (case 97).

**10. The unit tests and the seeded faults.**

The 20 cases of kind U exist: 67 to 82 as 19 tests of `logs/tests.rs` (two for case 70, three for case 81), 83, 84 and 86 as the three tests of `history/tests.rs`, 85 in `io.rs`; five more tests of `logs/tests.rs` hold the two faults of the acceptance test author that no case covered, the search text that is not kept, the search on bytes and the bound of the count. 25 new tests, as reported.

I seeded 45 faults of my own, one at a time, by an exact replacement of text in `logs.rs` (32), `io.rs` (7), `error.rs` (4), `log_store.rs` (1) and, for M12 of 114, `history.rs` (1). After each: the unit tests and the frozen target under an alarm, `git checkout -- <file>`, and an empty `git status --porcelain` before the next. No run hit its limit. The list is `target/cr1-112/faults/faults.txt`, the results `target/cr1-112/faults/summary.txt`.

| Caught by | Count | Which |
| --- | --- | --- |
| Unit tests and frozen tests | 17 | R01, R02, R03, R09, R11 to R18, R25, R26, R29, R46, R47 |
| Unit tests alone | 11 | R04, R06, R20, R23, R24, R27, R31, R32, R35, R36, R37 |
| Frozen tests alone | 12 | R05, R08, R10, R19, R21, R22, R28, R30, R40, R41, R42, R44 |
| Nobody | 5 | R07, R33, R34, R43, R45 |

| Fault | Statement | Seeded as | Unit tests | Frozen tests |
| --- | --- | --- | --- | --- |
| R01 | SR9 | a search text of exactly 16 384 bytes is in no line | 1 fails | case 56 |
| R02 | SR3 | the prefix of a line is searched too | 1 fails | cases 46, 54 |
| R03 | SR2 | a run exactly as long as the text is not searched | 1 fails | cases 55, 56 |
| R04 | SR1 | the empty search text is a search | 1 fails | pass |
| R05 | FI4 | a position other than 0 of an empty log is accepted while the attempt runs | pass | cases 16, 19, 66 |
| R06 | FI2, FI3 | a log gone at the open is the empty log also after the end | case 70 | pass |
| R07 | FI6 | the read of the note is one byte short | pass | pass |
| R08 | SR2 | the kept part of a line of exactly 16 413 bytes is dropped | pass | case 34 |
| R09 | DL1 | a line of exactly 16 413 bytes is too long | case 81 | cases 34, 40, 56 |
| R10 | SR6 | with a search the note is not offered | pass | cases 48, 65 |
| R11 | DL1 | a second note is offered as an entry | 1 fails | case 55 |
| R12 | DL2 | `first` is the damaged line met first | 3 fail | cases 55, 57 |
| R13 | TL5 | a tail that a limit ended is cut | case 78 | cases 58, 60 |
| R14 | TL4, TL6 | `next` of a tail is the end of the file with the fragment | case 79 | case 32 |
| R15 | TL1 | no line feed in a scan above `H` is an empty answer | case 79 | case 62 |
| R16 | FW2 | `W` is counted from the start of the file | cases 78, 79, 80 | cases 59, 61, 62 |
| R17 | FW4 | `more` is true at the end of a log with a fragment | case 79 | cases 21, 32, 41, 62 |
| R18 | FW5 | a scan forwards without a line feed is a cut | case 79 | case 62 |
| R19 | FI5 | 36 bytes without a line feed are the empty log | pass | case 22 |
| R20 | FW1 | the end of the file is a position inside a fragment too | cases 68, 69 (by the count of operations) | pass |
| R21 | AT2 | the first of two attempts with one number | pass | case 09 |
| R22 | AT3 | `ended` of the last attempt, not of the chosen one | pass | cases 04, 10 |
| R23 | SC1, BD3 | a piece is 32 768 bytes | case 69 | pass |
| R24 | section 6 | an empty file is read | case 68 | pass |
| R25 | PO1 | positions are counted without the gap | 4 fail | 13 fail |
| R26 | FW3 | `next` after a refusal is the position after the refused line | 4 fail | 12 fail |
| R27 | 5.2 | the count of damaged lines wraps | 1 fails | pass |
| R28 | AT2 | `NoAttempt` names another number than the request | pass | cases 05, 06, 13, 52, 66 |
| R29 | FI1 | a folder at the log path is a missing log | case 68 | cases 26, 66 |
| R30 | FI1, A5 | the look follows a link | pass | case 26, and 9 cases of the three older targets |
| R31 | VR4 | a short read is no failure | case 76 | pass |
| R32 | FI2 | nothing at the path fails the open | case 70, both tests | pass |
| R33 | L4, VR2 | the size is taken by the path, not from the handle | pass | pass |
| R34 | 114, HF4 | `each_entry` leaves out a name that is not UTF-8 (M13 of 114) | pass | pass (`state_history`) |
| R35 | 114, HE2 | a document gone at the read is reported (M12 of 114) | 1 fails | pass (`state_history`) |
| R36 | 114, HF4 | the conversion drops what is not text | 1 fails | pass (`state_history`) |
| R37 | FI2 | the kind of the opened handle is not looked at | case 71 | pass |
| R40 | 5.3 | another number in the message of `NoLineEnd` | pass | case 62 |
| R41 | 5.3 | the message of a missing attempt worded otherwise | pass | case 66 |
| R42 | 5.3 | the two values of `NotAPosition` exchanged in its message | pass | case 66 |
| R43 | 5.3 | `#[source]` taken from `Unsupported` | pass | pass |
| R44 | SC1 | the bound is one byte more | pass | cases 01, 58, 62 |
| R45 | TH1 | the reading runs in place | pass | pass |
| R46 | TL2 | the first line of the log is not examined by a tail | 10 fail | 27 fail |
| R47 | SR2 | the parts of a line across two pieces joined in the wrong order | 5 fail | 5 fail |

The five that nobody catches:

- R07: finding 1.
- R45: finding 2.
- R34: only case 53 can catch it, and only on Linux, as section 10 says (point 9). No finding.
- R33: no test can stage it, because the action of the test runs before an operation and never inside the one operation that opens and asks the handle. By reading the size is `file.metadata()` of the opened handle (case 88). No finding.
- R43: no fault. `thiserror` takes a member named `source` as the source with or without the attribute, so nothing changes.

So of 43 faults that change what the code does and that a test on this system could meet (45 without R43 and R33), 40 are caught and 2 lead to findings 1 and 2; R34 waits for Linux. The developer's four (46, 73, 25, 125) are not among mine.

**11. Code rules.** No finding.

- No `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!` in the product files of the diff (`unwrap_or` and `unwrap_or(&[])` are not `unwrap`); the linter with `-D warnings` is green for both targets.
- `ReadLogError`: variants, members and messages are those of section 5.3, each message in lower case without a full stop, the failing value in the members, the cause as `#[source]` in `Unsupported` and `Worker`, `#[from]` for `State` and `Storage`; not `#[non_exhaustive]`; no `anyhow`, no `Box<dyn Error>`, no `String` as an error.
- No printing, no log line, no clock, no sleep, no timer, no `unsafe`, no `cfg(target_os)`; `std::os::unix::fs::FileExt` is `std`.
- No type that is read from a file or a request is defined here, so no `deny_unknown_fields` is owed.
- No public item of 110, 111 or 114 changes: `error.rs` loses one `use` line and gains the new type; `lib.rs` gains re-exports and documentation; `file.rs` gains one private module.
- Changed files: nine under `crates/pero-state/src/`, the 112 section of `docs/open-questions.md`, the five files of the task folder and the eleven frozen tests. No manifest, no lock file, nothing of the contracts, the platform module or the wrapper.

## The cases of kind R

| Case | Holds | By |
| --- | --- | --- |
| 87 | yes | One `io.open` in `logs.rs`; every read through `Log::read_at` and the handle; the path only in the look, the open and errors |
| 88 | yes | `logs.rs` names nothing of `std::fs`; no file call outside `io.rs` in the crate; `open` and `read_at` only open for reading, ask the handle and read |
| 89 | yes | Paths come from `layout.step_state` and `layout.log_file` with the run, the step key and the attempt number; `layout.rs` is not in the diff |
| 90 | yes | Point 3; the search text is copied only up to 16 384 bytes |
| 91 | yes | `read_step` first, on the calling thread; one `off_thread`; `JoinError` becomes `Worker`; the closure owns `path` and `ask`. See finding 2 for the missing test |
| 92 | yes | No error holds bytes of a file; `Malformed` loses its `start`; nothing is logged or printed. See finding 3 |
| 93 | yes | No clock, no wait, no second try; `FileStore` has no new member |
| 94 | yes | Section 5 word for word; no public module; the crate documentation names `LogStore` and the second work that leaves the calling thread; `count` saturates |
| 95 | yes | Point 7 |
| 96 | yes | `Examining::examine` in the order of step 8; point 2 for the search |
| 97 | yes | Point 11 and point 9 |

## What was run

All in the worktree, on macOS, each under a time limit, the built binaries under an alarm. No run hit its limit.

- `scripts/check.sh` on the committed tree: exit 0, “all checks passed”, 2 334 tests passed, none failed, none ignored (`target/cr1-112/check.log`).
- `cargo test -p pero-state`: 89 passed. Frozen targets: `state_logs` 67, `state_runs` 76, `state_workflows` 95, `state_history` 62, `wrapper_logs` 25, `wrapper_logs_pure` 49, `skeleton` 43, all passed. The unit tests and the four state targets were built and run once more after the last seeded fault was restored: the same counts.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0. `cargo build --workspace --locked`: exit 0.
- The freeze: `git diff --exit-code 1c331a6f56914f3028fd2daf10da4fd04742386f HEAD -- tests/acceptance/tests/state_logs` is empty, and `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists the 11 added files of that folder and nothing else.
- The comparison, the cost, the memory, the kinds, the pipe, the dropped futures, the symbols and the 45 seeded faults, as the points above report them.

## What I could not check

- Nothing ran on Linux: the Docker daemon of this machine is not running, and I did not start it. The linter for the Linux target is green. Case 53 of 114, and with it what `each_entry` does with a name that is not UTF-8 (seeded fault R34), gets its verdict on the Linux check of the pull request: the test now fails there when it cannot run, and no longer passes without a verdict. Whoever reads that check should look for case 53 in it.
- The window between the look and the open (A6) cannot be staged from outside a call; unit cases 70 and 71 stage it with the action for a removed log and for a folder, not for a pipe, which would hold the test.

## For the person and the main session

- A1, the bound of 64 MiB as a ceiling for a later cap of the log, is still the person's to confirm; the code takes it as the specification has it.
- A5, the one rule on links below the data root, is still open as the third instance of A5 of 114; what the code does is what decision D12 says.
- 300-assembly: the cap of the blocking threads (point 6).
- A8 is real and easy to make by hand: a note with `bytes` near the largest number makes a client that follows `next` read the same entries without end (54 such files in the comparison). No writer makes such a note, and the specification accepts it; 151 should know of it.

## The tree and what is left

- The source tree is at its committed state: `git diff HEAD -- crates tests` is empty, and `git status --porcelain` showed this file alone before the commit.
- What I changed and restored, one at a time, each with `git checkout -- <file>`: the constant `LOG_SCAN_LIMIT` in `log_store.rs` (five values, for the builds of the comparison), the 45 seeded faults in `logs.rs`, `io.rs`, `error.rs`, `log_store.rs` and `history.rs`, one of them twice, and the three derives of finding 3, taken out once.
- Nothing was deleted, and no process was signalled. `pgrep -fl 'state_logs|/out/pero_state-|cr1-112'` shows no process.
- Left under the git-ignored `target/cr1-112/` (124 MB), which `cargo clean` in the worktree takes: the scratch crate `probe/` with the reference reader and the generators, its build output `probe-target/` (108 MB), the built probes in `bin/` (12 MB), the fault list, the two scripts and the results in `faults/`, the outputs of all runs (`*.txt`, `check.log`) and one saved file of a difference of the faulty build, `difference-15-86.log`. `target/cr1-112/tmp/` is empty: every scene lived in a temporary folder that removed itself. `target/debug/` holds the builds of the committed tree. Nothing needs `rm`.
