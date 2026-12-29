Verdict: approved

# Design review 2 of 112-state-logs

Reviewed: the change of iteration 2, `git diff ef16a41 acd65b5` (`spec.md`, `test-cases.md`, `notes.md` and the section `## 112-state-logs` of `docs/open-questions.md`), and the four files as they stand at commit `acd65b5`, against design review 1, `CLAUDE.md`, the specifications of 013 (B14 to B20) and 015 (F7, F8), the board as the branch `board` holds it, and the merged code of `crates/pero-contracts/` and `crates/pero-wrapper/`.

No P0, no P1 and no P2 is open. Both P2 findings of design review 1 are closed, and the values that closed the second one were produced again by my reader of iteration 1 and by the designer’s reader. The interface, section 6 and the examples of section 8 are byte for byte those of iteration 1. Three P3 findings go to the backlog: one of design review 1 that the designer left there, and two new ones. Section 4 is addressed to the acceptance test author.

## 1. The findings of design review 1

| # | Level | State | Where it is closed, and how I checked it |
| --- | --- | --- | --- |
| 1 | P2 | Closed | D2, the comment of `LogRead::answer` in 5.1, the first paragraph of section 7, scope item 1, one clause of D1, N1, N5 in four items, section 12 (“Rulings” and “Contracts”), A1, which now names B14, and the entries of A1 and of 021 in `docs/open-questions.md`. Every place that told 151 to send the answer of a cut read is gone: I searched the four files for “pass it on”, “passes a cut” and “022”. The first two are nowhere, and the old proposal of 022 stands only in the part “Design, iteration 1” of `notes.md`, which its part “Design, iteration 2” overrules in its first paragraph. The board holds the widened 021 with the words “Start it after the design of 112 is approved. A cut read from the end is never sent”, so the sentence “the main session has written that on the board” is true. The join that N5, item 1, describes is right: point 4 of section 3. It opened one small thing, finding 11 |
| 2 | P2 | Closed | SR2 has the sentence; case 59 has `.after(0).search("row 07340 ")`, case 60 has `req().search("row 71148 ")`, unit case 81 has `TALL` with two requests. All four values were produced by both readers (section 5, the run `new`), and each of the four texts is found once within its scan, at a place that lies across the end of a piece. A reader that searches the part of a line in each piece by itself now fails two kind A cases and one kind U case |
| 3 | P3 | Closed; it opened finding 10 | New statement SR9, D8, case 56 with two requests, kind R case 96. Point 2 of section 3 |
| 4 | P3 | Open, for the acceptance test author | Left to that author as agreed. Section 4 says what to do |
| 5 | P3 | Closed | Section 12, “Proposed task”, and A6: 115 depends on 135 alone, and “follows no link” is asked of the design of 135 or becomes a platform part of 115 |
| 6 | P3 | Closed | A1 and its entry say what the bound costs (the cap of a log can never be set above 64 MiB) and what it never touches; D8 and N13 say the same |
| 7 | P3 | Closed | D12 and A5: the third instance of A5 of 114, and the two answers within one call are named |
| 8 | P3 | Closed | BD2 counts the copy of the search text, made only of a text of at most 16 384 bytes; kind R case 90 holds it. The sum stays under 2 MiB: 65 536 + 2 × 16 414 + 16 384 + 1 048 576 bytes and the 1 000 entries around their texts |
| 9 (a) | P3 | Open, for the acceptance test author | Section 4 |
| 9 (b) | P3 | Open, optional, for the acceptance test author | Section 4 |
| 9 (c) | P3 | Closed | GA2 in the cases 10, 46 and 56, PO3 in 40 and 53, TH3 in 91 |
| 9 (d) | P3 | Open, in the backlog | Finding 9 (d) below |
| 9 (e) | P3 | Closed | Section 10, item 2 |
| 9 (f) | P3 | Closed | N15 |
| 9 (g) | P3 | Closed | A8 and its entry. `crates/pero-contracts/src/step_log/map.rs` adds with `saturating_add` throughout, so the sentence is true of the code |

## 2. Findings of this review

No P0, P1 or P2.

### P3, for the backlog

**9 (d). P3, carried from design review 1. `cut` is true for a tail whose budget is full by the count of entries.** TL5, A13, unit case 79. The designer leaves it: it would change TL5 and one confirmed value of case 79, and A13 now says what the flag costs 151 there. I agree that it does not belong into this iteration. What would close it, in a later task: `cut` is `false` when `entries()` equals `limit()`, and the row of case 79 for `.limit(2)` with a scan of 100 bytes then says “not cut”.

**10. P3, new. No case holds the note under a search text that no line can hold.** SR9 (“the note is offered as always (SR6)”); the cases 48 and 56. Case 56 holds the two other halves of SR9 on `D3`: the border between 16 384 and 16 385 bytes, and that a line that is too long is still counted. `D3` has no note. A store that handles a long search text on a path of its own could lose the note there and pass every case. It is small, because case 56 already forces the scan to be made. **Acceptance test author, on the word of the review, if wanted:** one more request in case 48, section 4 has it. Ran: `run-note.txt`.

**11. P3, new, for the design of 151. N5 does not say what an error of a later call of a join is.** N3; N5, items 1 to 3. N3 is right for the one call that a request causes: `NotAPosition` is `invalid`. In a join, the `after` of the second and of every later call is a position that 151 took from an answer of the store, not one that the client sent. A later call is never refused on a log that grew or that dropped its middle (FW7; 015, F8.2), so an error there means damage, a file that somebody else put at the place of the log, or a log that was removed between two calls. For the client that is `internal`, or `not_found` for `NoLog` and `NoStepState`, and never `invalid`. Nothing of this task changes with it: one sentence in N5 when the specification is next touched, or the designer of 151 takes it from here. The same designer should know that the argument of item 3, “a log that is joined is not replaced on the way”, rests on N13, which is a note for a task that is not designed yet (123).

## 3. What the main session asked

1. **Each finding of review 1.** Section 1. The new values of the cases 56, 59, 60 and 81 were checked by a run with my reader of iteration 1 (`target/dr1-112/probe/src/naive.rs`, taken unchanged by its path) and with the designer’s reader (`target/design-112/proto/src/reader.rs`, unchanged), on files written with the public encoders of `pero-contracts`: 32 checks, no failure, and the two readers agree in every result and in every count of file operations. By hand they come to the same: `b(n)` starts at the offset 11 + 1 000 × `n`; forwards the 112th piece ends at 7 340 043 and from the end the 13th piece starts at 71 148 043, both the offset 32 of their line, between `row` and the space; in `TALL` the first piece ends at the offset 36 of the line of `t(655)`, between `row 006` and `55 `, and the 13th piece from the end starts at the offset 32 of the line of `t(91480)`.

2. **SR9.** It contradicts nothing, and it is no new limit.
   - *The contract of 013.* `RunLogRequest::validate` refuses only the empty text, the schema says `minLength` 1 and names no largest length, and the body of a request is bounded by `MAX_REQUEST_BYTES`. SR9 refuses no request: the store stays total (GA2), and for a text of more than 16 384 bytes it gives exactly what B17 gives, because B17 offers “only the lines whose `text` contains the search text”, and no line does. The note is still offered when the read passes it, and a line that is too long is still counted. So a client gets an answer without lines and no error. If somebody wants `invalid` there, that is a rule of the contract and a contracts task; nothing asks for it.
   - *“In no line” follows from statements that iteration 1 already had.* Step 8.2 of section 6 makes a line of more than `MAX_LINE_LEN` = 16 413 bytes damaged before the search, and step 8.3 searches the bytes of a line from the offset 29 on. So what is searched has at most 16 413 − 29 = 16 384 bytes, which is `MAX_TEXT_LEN` of 015. A text that is longer cannot lie in it. No assumption for the person is needed.
   - *The concept* says nothing on the length of a search text.
   - *Confirmed cases.* No value changed. Case 55 (lines that are not UTF-8 are searched) and the six old requests of case 56 give what they gave (run `new`).
   - *The sentence on a line that is not UTF-8* is true. A search text that is UTF-8 begins with a byte that is no continuation byte, and every character and every invalid sequence of a line holds, after its first byte, continuation bytes only. So the place where the text is found begins where a character or an invalid sequence begins, and from there on the bytes are the characters of the text: the whole of it lies in one run of valid UTF-8. By a run: 12 000 000 generated texts in two runs, 96 % of them not UTF-8, the search text found in 6.4 million of them, and no difference between the search at every offset and the search of the runs of valid UTF-8 that skips a run shorter than the text (`run-utf8-1.txt`, `run-utf8-2.txt`).
   - *The cost can be had without a dependency.* `<[u8]>::utf8_chunks` and `str::contains`, both of the standard library of the pinned toolchain, searched the slowest shape that I found in 0.13 s for the 4 088 lines of one scan; the search at every offset needs 5.49 s for the same lines (`run-cost.txt`). No test may measure this, and case 96 rightly holds it by reading.

3. **What changed without being said.** Nothing.
   - The sections 5.2, 5.3, 6 and 8 of the specification have the same SHA-256 in both commits.
   - The diff of the specification has twelve hunks: the first line, scope item 1, D1 (one clause), D2, D8, D12, the second item of section 3, the comment of `LogRead::answer`, the first paragraph of section 7, SR2, SR9, BD2, section 9, section 10 item 2, section 12, and A1, A5, A6, A8 and A13. All but one are named in the part “Design, iteration 2” of `notes.md`. The one that is not is the second item of section 3, which now names 021 and 115 where it said “one contracts task and one later task”; it follows from the ruling on 022 and states no behaviour. The report to the main session also leaves out scope item 1 and the clause of D1; both only say what finding 1 asked for.
   - `test-cases.md` has 103 rows in both commits. A script compared them column by column (`target/dr2-112/rows.txt`): 11 rows differ (10, 40, 46, 53, 56, 59, 60, 81, 90, 91, 96). In each of them every request and every expected value of iteration 1 stands as it stood, in its place; what is new is added behind it or is a name in the last column.
   - The change of `docs/open-questions.md` is one hunk inside the section of this task.

4. **B19 of 013 and several opens.** Rightly left to 151; it does not bind the interface of this task.
   - B19 and F8.1 of 015 speak of one read: “one answer is read from one version of the log file”. One call of the store is one open and one version (VR1 to VR3), and that is all the store can give and all it is asked for. Whether the command may answer from several calls of the store is a question about the command.
   - 151 never needs more than the interface has. `internal` for every cut read keeps B14, B15, B17 and B19 by the letter, and N5 says so. A store that handed out its handle, or a call that went on from one, is not needed for any choice that N5 names.
   - The join of item 1 is correct. The store starts a new budget with every call, and its fresh budget takes a first entry of any size. A budget of 151 over the joined entries that already holds entries holds at least as many entries and bytes as the fresh one of the store, so it refuses every entry that the store’s budget refused, and it may refuse earlier, which gives `next` at that entry and `more` true. When it refuses none, the `next` and the `more` of the last answer, which is not cut, are those of B15. `ended` from the first call keeps the order of B13.
   - What a join returns when the file changed between two calls is what a client gets that follows the log with two requests, which B19 itself promises through F8.3. So the join departs from the first sentence of B19 only, and the design of 151 has to say that or choose `internal`.
   - Once 021 has reworded B15, a cut forward read is sent as it is and no join is left there. The tail of item 2 stays a join for good, and with N13 it is met only on damage. Finding 11 has the one thing that I would add for 151.

5. **The acceptance test author.** Section 4.

## 4. For the acceptance test author

These four points are taken up on the word of this review and of design review 1. Nothing else of the cases changes, and every expected value stays as `test-cases.md` has it. This section repeats what design review 1 said, so that it need not be read for them.

**Case 26 (d), the named pipe: write it so that a wrong store fails the test and does not hang the target** (design review 1, finding 4). A store that opened the pipe would wait in `open` for a writer that never comes, and no time limit stands behind `cargo test`. Write (d) as case 24 of `tests/acceptance/tests/config_secrets/reading.rs` is written:

- On the test’s own thread: `scene([att(1, false)])`, then the pipe at `LOG(1)` with the command `mkfifo`, run to its end with its status checked. Helper files of other targets are not shared, so the target has its own small function for it.
- `tree()` may be taken before and after as for every `read`: `pero_acceptance::tree` reads the bytes of regular files only and lists a pipe without opening it. The test itself never opens the pipe, and nothing ever writes to it.
- A thread of its own, which is never joined, builds `FileStore::new(ROOT)`, makes both calls, `ready(store.read_log(&req()))` and `ready(store.read_log(&req().attempt(1).after(0)))`, and sends the two results through an `std::sync::mpsc` channel. The thread is needed because the call runs in place outside a runtime (TH1): a store that opened the pipe would block inside the one poll of `ready`.
- The test waits for the results with `pero_acceptance::wait_for`, which polls `try_recv`: `Empty` is `None`, and `Disconnected` is a panic of the thread and fails the test at once. The watchdog of `wait_for` ends a test whose store never returns.
- Both results are `Err(NotAFile { path: LOG(1) })`. Then the same again with `att(1, true)` in a new `TMP`.
- The parts (a), (b) and (c) of the case stay as they are, without a thread.

**Case 51, `append(&out)`: it is the method of `LogFile`** (design review 1, finding 9 (a)). The conventions define `append(n, bytes)`, by hand; that is not what the case means. Keep the value that `LogFile::create(LOG(1))` returned and call its `append(&out)` with the bytes that `LogEncoder::push(2026-12-10T03:00:02.500Z, LogStream::Out, b"login with hunter2 ok\nnext line\n", &mut out)` gave, the encoder being `LogEncoder::new(&Mask::new(["hunter2"]))`. The expected results are those of the case. Run that way in iteration 1 with the real three types, they are: (1) `[] next 0`; (2) two entries, the text `login with *** ok` at the position 0 and the text `next line` at the position 47, `next` 86; the search for `hunter2` gives no entry, with `next` 86; the search for `***` gives the first entry alone.

**Optional row 24 (g): a line at the place of the note that has no line feed among its first 83 bytes, while the file goes on** (design review 1, finding 9 (b)). `one(bytes)` with `pero-log 1 gap=45` and a line feed, then the line of e1, then the line of `long` of `D3`. `refused(req())` and `refused(req().attempt(1).after(0))` both give `NoNote { path: LOG(1), at: 45 }`. It checks FI6. Both readers gave it in iteration 1.

**Optional request in case 48: the note under a search text that no line can hold** (finding 10 of this review). On `one(E3)`: `got(req().search(t))` with `t` = 16 385 times `x` gives `[g3@45] next 244`, clean. It checks SR9 with SR6. Both readers gave it (`run-note.txt`); they gave the same for a text of 1 048 576 bytes and for `req().attempt(1).after(0).search(t)`, and `[] next 244` for `req().attempt(1).after(131).search(t)`.

If the two optional points are taken, say so in the list of tests in `notes.md`, with the words “on the word of design review 2”.

## 5. For the person

- **A1, the bound of 64 MiB for one call.** My word is as in review 1: keep it. What is the person’s to decide is its price, which A1 now names: the cap of a log, and the largest cap that a configuration may set, can never be above 64 MiB (N13); the concept names about 50 MB as an example. The other choice is no bound, with the cap of 123 as the one bound of the product; that removes `LOG_SCAN_LIMIT`, `cut`, `NoLineEnd` and six statements (SC1 to SC4, TL5 and FW5), which is a change of this specification, and drops the forward half of 021. Until the person answers, nothing waits: the design is built with the bound, and no command sends the answer of a cut read.
- **A5, links.** Not a question of this task. It is the third instance of A5 of 114, the one rule of the crate on links below the data root, which 113 needs before it removes folders. What 112 does is safe with either rule.

## 6. The board

- **021-contracts-run-list-next** is as the board has it since design review 1: widened by the forward half of the cut read, no task 022. With this approval its condition “start it after the design of 112 is approved” is met. The specification hands its designer three points in section 12, “Contracts”. The design of 151 waits for 021.
- **115-state-log-open** is proposed for the backlog at P3 and depends on 135 alone. It is not a line of the board today; nothing waits for it.
- The three P3 findings of section 2 are for the backlog: 9 (d) for a later task of the state store, 10 optional for the acceptance test author, 11 for the design of 151.

## 7. What was run, and what was not

Run, on macOS, in the worktree, each under a time limit, with the output in files under `target/dr2-112/`:

- The scratch crate `target/dr2-112/probe/` (`dr2probe112`, its own workspace and target folder, the contracts crate by its path), built twice offline: exit 0.
- `new` (`run-new.txt`): 32 checks, no failure. Case 56, the six old requests and the two new ones, and three border rows of my own (16 383 bytes; 16 384 and 16 385 bytes read forwards). Case 81, the two requests on `TALL`, 157 file operations each. The cases 59 and 60, every request, old and new, 1 028 file operations for each read that is cut. For each of the four new search texts: found once within its scan, and that place lies across the end of a piece; the text of case 69 does not.
- `utf8` twice (`run-utf8-1.txt`, `run-utf8-2.txt`): 12 000 000 texts, no difference.
- `cost` (`run-cost.txt`): seven shapes of a line; by runs of valid UTF-8 the slowest needs 0.13 s for one scan.
- `note` (`run-note.txt`): 9 checks, no failure; `E3` with search texts of 16 385 and of 1 048 576 bytes, from the end and from the positions 0, 45 and 131.
- A comparison of the rows of the two versions of `test-cases.md` (`rows.txt`) and of the SHA-256 of the sections 5.2, 5.3, 6 and 8 of the two versions of the specification.

Not run, and not checked:

- `scripts/check.sh` and the tests of the workspace: the design changes no code.
- Any `pero wrapper` or `pero daemon`. Nothing on Linux. No cold cache and no loaded disk.
- The designer’s Python probe (`target/design2-112/probe.py`) was read, with its output, and not run again.
- The product does not exist yet: every value is of two readers that are not it.
- What the cases expect of the step state, of the attempt and of the kind of the entry at the log path was derived by reading in iteration 1 and not looked at again; iteration 2 changed none of it.
- That `str::contains` is linear is taken from its documentation and from the timings, not proven.

## 8. What is left behind

Nothing in the source tree, nothing in the session scratchpad and nothing in the system temp directory: the temporary folders of the probe were removed by the probe. Nothing was deleted, and nothing needs `rm`. No process of this session is left (`pgrep -fl dr2probe112` shows none).

Under the git-ignored `target/` of the worktree, which `cargo clean` there takes:

- `target/dr2-112/`, 168 MB: `probe/` (the scratch crate), `probe-target/` (its build), `big.log` (the one large file, 72 000 011 bytes, last written as `BIG`), `build-1.txt`, `build-2.txt`, `run-new.txt`, `run-utf8-1.txt`, `run-utf8-2.txt`, `run-cost.txt`, `run-note.txt`, `rows.txt`, `cases-old.md`, the four diffs `spec.diff`, `cases.diff`, `notes.diff` and `oq.diff`, and `board.md` with the empty `board.err`.
- `target/dr1-112/`, 132 MB, of design review 1, read and not changed; the probe of this review takes `probe/src/naive.rs` from it by its path.
- `target/design-112/` (519 MB) and `target/design2-112/` (20 KB) are the designer’s and were read only.
