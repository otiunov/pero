# 112-state-logs: notes

## Design, iteration 1

### What was written

- `tasks/112-state-logs/spec.md`: the scope, the decisions D1 to D16, the interface, how one call reads (section 6), the statements of section 7, the examples X1 to X16 and S1 to S7, the work of the developer from the backlog of 114, the files, the proposed tasks, the notes N1 to N15 for other tasks and the assumptions A1 to A14.
- `tasks/112-state-logs/test-cases.md`: 103 cases. Kind A: 1 to 66 (66). Kind U: 67 to 86 (20). Kind R: 87 to 97 (11). Kind C: 98 to 103 (6). No case of kind I: nothing of this task is reachable through the socket before 151.
- `docs/open-questions.md`: a new section `## 112-state-logs`, placed between the section of 114 and `## 121-wrapper-logs`, with an empty line before both headings.

### The design in a few lines

- One trait, `LogStore`, with one method: `async fn read_log(&self, request: &RunLogRequest) -> Result<LogRead, ReadLogError>`. The query is the request of 013 as it came, and the answer of the command is `LogRead::answer`, a `RunLogResponse` of 013. `LogRead` adds two members that only the daemon sees: `cut` and `damaged`. No contract type is new.
- The tail is a request without `after`, a search is one with `search`, and following is a request with `attempt` and `after`: 013 defines following as a poll with a position (B19, B20), so the store never waits, reads no clock and keeps nothing between two calls.
- One call reads the step state once, looks at the log path without following a link, opens the file once and reads everything through that handle, in pieces of 65 536 bytes: from the end backwards without `after`, forwards with it. A line boundary is a line feed, which the format of 015 allows in no other place.
- One call reads at most `LOG_SCAN_LIMIT` = 64 MiB of a log. A read forwards goes on from `next`; a read from the end that reaches the bound is marked with `cut`.
- A damaged line is passed over and counted, and never fails a call. A header that is not one of a step log, a note that is not at its place and a link, a folder or a named pipe at the log path fail it, with typed errors that hold no byte of the file and never the search text.
- The store reads only: the two new file helpers open and read.

### What was run

Everything ran in the worktree, with a time limit, with the output in files under `target/design-112/`. No run hit its limit.

- A throwaway prototype, the crate `proto112` under `target/design-112/proto/`, no member of the workspace, with its own target folder `target/design-112/proto-target/`. It depends on `pero-contracts` by path and holds a reference reader (`src/reader.rs`) with the bound of the scan as a parameter. Five builds with `cargo build --offline`, release and dev, each with the exit code 0 (`build-1.txt` to `build-5.txt`).
- `proto112 values` (`values-1.txt`): the files E1 to E4, the files without a whole header, the refused headers, the six forms of a missing note, `G0`, `D1` to `D3`, and the scans of 30 to 214 bytes on small files.
- `proto112 big`, release and dev (`big-1.txt`, `big-2-debug.txt`): a log of 72 000 011 bytes with lines of 100 bytes.
- `proto112 big2`, dev (`big2-debug.txt`): `BIG`, `ZEROS(0)` and `ZEROS(1)`.
- `proto112 extra` and `extra2`, release (`extra-1.txt`, `extra2-1.txt`): `MANY`, `WIDE`, `TALL`, the search of case 50, the three lines of case 57, the walks with `limit` 1 over E1 to E4.

Measured, on a machine under load, so as an order of size and not as a promise:

- A tail with the default limits of the 72 MB log reads 65 572 bytes in two reads, in under a millisecond; with the largest limits it reads three pieces. Neither depends on the size of the file.
- A search that passes the whole scan of 64 MiB takes 0.09 to 0.14 seconds in a release build and 0.6 to 0.95 seconds in a dev build. That is the longest that one call holds a blocking thread on a local disk.
- `BIG` (72 000 lines of 1 000 bytes) is written in about 0.6 seconds through a buffered writer; `ZEROS(k)` is a sparse file and costs no time to make.

### Which expected values come from where

- Produced by the prototype: the entries, positions, `next`, `more`, `cut` and damaged counts of every case of 2 to 62 and of 67 to 80 that reads a log file, and the number of reads of a log.
- Derived from the statements and not run: everything about the step state and the choice of the attempt (the cases 3 to 14, apart from the entries); the kinds of entry at the log path (the cases 26 and 27); the case with the types of the wrapper (case 51), which was checked by reading `crates/pero-wrapper/src/mask.rs` and `encoder.rs`; the messages of case 66; the unit cases 70 to 77 and 81 to 86.
- The counts of operations of the cases 68 and 69 are the reads of the prototype plus 3, for the read of the step state, the look and the open, which the prototype does not make. One difference: the prototype makes one read of no bytes for a file of no bytes, and the specification makes none, so that count is 3.

### What was not run

- `scripts/check.sh`, `cargo test --workspace` and every other build of the workspace: the design changes no code.
- No `pero wrapper` and no `pero daemon` was started.
- The prototype is not the product: it has no step state, no look and no open helper, no thread and no failure switch.

### Decisions on the findings handed over

- **Code review 1 of 111, findings 2 and 3** (mutant M21; the walks of case 79): they do not touch this task. Both are about the count of surviving versions in `src/file/workflows.rs` and its tests, and this task reads no file of a workflow and does not edit that file. They stay in the backlog; the board can move them to the next task that works on the workflow part of the crate.
- **Backlog of 114** (`tasks/114-state-history/code-review-1.md`), specification section 10:
  1. The test `a_document_that_is_gone_at_the_read_is_taken_as_nothing_there` never reaches the read: the developer closes it, with the action before the n-th operation that this task adds to the test switch of `Io` (decision D16, case 83).
  2. Case 53 of 114: the developer closes it. The test fails on Linux when the file system refuses the name, and elsewhere writes its line with `writeln!` to `std::io::stderr()` (case 84, command 102); the conversion of a name becomes a private function with a unit test on bytes, without a file (case 85). The first run of case 53 itself is still the Linux check of the pull request.
  3. The runtime built by hand becomes a `LocalRuntime` (case 86): the developer closes it.
  4. The empty line before `## 121-wrapper-logs`: closed by this design, because the new section stands there and ends with one.

  None of the four touches a frozen test or an approved statement of 114.
- The code review of 114 says that every other section of `docs/open-questions.md` is set off by an empty line. That is not so: twelve more headings have none before them (lines 69, 87, 113, 210, 255, 272, 301, 342, 366, 419, 466 and 488 of the file on main at ba6a6c4). They are left as they are, and the entry in `docs/open-questions.md` says so.

### Proposed tasks, for the main session

- `022-contracts-run-log-cut` (Contracts; depends on 013; the design of 151 waits for it): B15 and B17 of 013 and the comments of `RunLogResponse::more` and `RunLogResponse::next` do not allow an answer that ends at a bound of the daemon. See assumption A1.
- `115-state-log-open` (State store; depends on 135 and 018; backlog): an open that does not wait and follows no link, from `pero-platform`, in place of the look before the open. See assumption A6.
- No split: the task stays one pull request.

### Questions for the person

- **A1.** One call reads at most 64 MiB of a log. The other choice is no bound: then a call reads a file of any size, B15 and B17 hold by the letter, and `LOG_SCAN_LIMIT`, `cut`, `NoLineEnd` and the statements SC1 to SC4 go.
- **A5.** A link at the place of a log is an error, and a link at a folder on the way is followed. With 110 and 111 (links are followed) and 114 (none is followed) the crate then has three answers to one question.

### Left behind

Nothing in the source tree. Everything below is under the git-ignored `target/design-112/` of the worktree, about 520 MB, and `cargo clean` in the worktree takes it; nothing was deleted and nothing needs `rm`.

- `proto/` (the prototype: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/reader.rs`) and `proto-target/` (its build output, 289 MB).
- `scratch/` (230 MB): 219 small files `case-*.log`, and four large ones, none above 1 GB: `big-small-lines.log` and `big-1000.log` (72 000 011 bytes each), `zeros-0.log` (67 108 875 bytes) and `zeros-1.log` (67 108 876 bytes), the last two sparse.
- The outputs `build-1.txt` to `build-5.txt`, `values-1.txt`, `big-1.txt`, `big-2-debug.txt`, `big2-debug.txt`, `extra-1.txt`, `extra2-1.txt`, and two extracts of the board, `board.md` and `board-112.txt`.

No process of this session is left: `pgrep -fl proto112` shows none.

## Design, iteration 2

Design review 1 (`design-review-1.md`) ended with changes requested: no P0, no P1, two P2 and seven P3. This part says what iteration 2 did with each finding. Where it differs from “Design, iteration 1” above, this part holds: in particular the task 022 that iteration 1 proposed does not exist, A5 is no longer a question of its own for the person, and the sentence “the answer of the command is `LogRead::answer`” holds only for a read that is not cut.

### The findings, by their numbers

1. **P2, closed.** `LogRead::answer` is the answer of the command only when `cut` is `false`, and no command sends the answer of a cut read while B14, B15 and B17 of 013 read as they do. Written in: decision D2 (with 013 and D3 of 114 as what it follows from); the comment of `LogRead::answer` in section 5.1; the first paragraph of section 7; scope item 1 and one clause of D1; note N1; note N5, which is new text in four items; section 12, “Contracts”, which replaces the proposal of 022; assumption A1, which now names B14; and the entry on the contracts task in `docs/open-questions.md`. The ruling of the review is taken as it stands: there is no task 022, the contracts task 021 of the board is widened by the forward half (one sentence of B15 and the comments of `more` and `next` of the answer; no wire change), it starts after this design is approved, and a cut read from the end is never sent. Until 021 is merged, and for good for what it leaves as it is, 151 keeps the rules itself: forwards by reading on from `answer.next` and joining the answers under one budget of its own up to a bound of its own, with `internal` beyond it; from the end from forward reads within the same bound, or with `internal`.
2. **P2, closed.** Statement SR2 has one more sentence: a line that lies in two pieces of the scan is searched as one line. Case 59 has the request `.after(0).search("row 07340 ")` with `[b(7340)@7340000] next 67108000 more`, `cut` true; case 60 has `req().search("row 71148 ")` with `[b(71148)@71148000] next 72000000`, `cut` true; both name SR2, and a paragraph before the table says where the pieces end. Unit case 81 has `TALL` with two requests whose text lies across the end of a piece, forwards and from the end. Section 9 of the specification names the three places. How the values were checked is below.
3. **P3, taken.** New statement SR9: a search text of more than 16 384 bytes is in no line, and for every other text the search of one line costs time in proportion to the bytes of the line plus the bytes of the search text. Decision D8 now says that its time is the one of a short text. Kind R case 96 holds the cost by reading; no test measures time. Case 56 has two more requests, a search for the 16 384 bytes of the text of `long` and one for 16 385 bytes, which hold the border of the new sentence and name SR9 and GA2.
4. **P3, left for the acceptance test author**, as the review and the main session say. Case 26 (d) is not rewritten. A paragraph at the head of `test-cases.md` points that author to the finding.
5. **P3, taken.** Task 115 depends on 135 alone, stays in the backlog at P3, and “follows no link” is asked of the design of 135 or becomes a platform part of 115: section 12, “Proposed task”; assumption A6; the entry of A6 in `docs/open-questions.md`.
6. **P3, taken.** A1 says what the bound costs (the cap of a log can never be set above 64 MiB, N13, which is the question that is really the person’s) and what it never touches (with that ceiling, once 123 is merged, no log that the wrapper wrote is ever cut): section 13, A1; section 12, “Rulings of design review 1” and “Contracts”, “How often”; note N13; decision D8; the entry of A1 in `docs/open-questions.md`.
7. **P3, taken.** A5 is the third instance of A5 of 114 and no new question; within one call a link at `state.json` is followed and a link at the log beside it is an error: decision D12; section 13, A5; section 12, “Rulings”; the entry of A5 and the first paragraph of the section in `docs/open-questions.md`, which now marks A1 alone for the person.
8. **P3, taken.** BD2 counts the copy of the search text, and that copy is made only of a text of at most 16 384 bytes, because a longer one is in no line (SR9). Kind R case 90 holds it.
9. **P3, small things.**
   - (a) Case 51, `append(&out)`: **left for the acceptance test author**; the paragraph at the head of `test-cases.md` points to it.
   - (b) An optional row 24 (g): **left for the acceptance test author**; the same paragraph.
   - (c) **Taken.** GA2 is named in the last column of the cases 10 and 46 (and of 56), PO3 in 40 and 53, TH3 in 91, whose text now also asks that the closure hold no reference to the store.
   - (d) **Left for the backlog.** `cut` could be `false` when a tail is full by the count of entries. That changes statement TL5 and one expected value of unit case 79 (`.limit(2)` with a scan of 100), which the review confirmed by a run, and closing a P3 does not force it. A13 and its entry now say what the flag costs 151 there.
   - (e) **Taken.** Section 10, item 2, says that item (a) narrows one sentence of case 53 in the test cases of 114 and that the code reviewer holds the developer to the item.
   - (f) **Taken.** N15 says what one call holds while it runs and that the number of blocking threads is the bound on a burst of log requests.
   - (g) **Taken.** A8 and its entry have the sentence on a note whose `bytes` is near the largest number.

### Cases that are new or changed

No case is new, and no expected value of iteration 1 is changed. The totals stay: 103 cases, 66 of kind A, 20 of kind U, 11 of kind R, 6 of kind C.

- Kind A, requests added: 56 (two), 59 (one), 60 (one).
- Kind A, a name added to the last column and nothing else: 10, 40, 46, 53.
- Kind U, a file and two requests added: 81.
- Kind R, points added: 90, 91, 96.
- The head of the file has three new paragraphs: what iteration 2 changed, where the added values come from, and the pointer for the acceptance test author. The part on the scan has one new paragraph on where the pieces end.

### How the expected values of finding 2 were checked

By hand, against sections 6 and 7, and by a run.

- `BIG` has the header of 11 bytes and lines of 1 000 bytes, so `b(n)` starts at the offset 11 + 1 000 × `n`, and its text starts at the offset 29 of the line (015, W1): `row ` at 29 to 32, the number at 33 to 37, a space at 38.
- Case 59, `.after(0).search("row 07340 ")`. The start offset is 11, so the pieces of operation 7 end at 11 + 65 536 × `k`. For `k` = 112 that is 7 340 043, and 7 340 043 − 7 340 011 is 32: the piece ends after `row`, and the space and the number begin the next piece. Only `b(7340)` holds the text. `W` is min(72 000 011, 11 + 67 108 864) = 67 108 875; the last line whose line feed is before `W` is `b(67107)`, so by FW5 `next` is 67 108 000, `more` is true and `cut` is true, as in the first request of the case. One entry is far below the budget.
- Case 60, `req().search("row 71148 ")`. The pieces start at 72 000 011 − 65 536 × `k`. For `k` = 13 that is 71 148 043, and 71 148 043 − 71 148 011 is 32. `W0` is 72 000 011 − 67 108 864 = 4 891 147, so the lines within the scan are `b(4892)` to `b(71999)` (TL2), and `b(71148)` is among them. No line is left, nothing is refused and `W0` is above `H`, so by TL4 and TL5 `next` is 72 000 000, `more` is false and `cut` is true.
- Unit case 81, `TALL` (lines of 100 bytes). Forwards the first piece ends at 65 547, the offset 36 of the line of `t(655)`, inside the number: `row 006` and `55 `. From the end the 13th piece starts at 10 000 011 − 851 968 = 9 148 043, the offset 32 of the line of `t(91480)`. The file is below the bound, so neither read is cut, and both read every piece.
- Case 56, `D3`. The text of `long` is 16 384 times `x`, so a search for exactly those bytes offers `long`, and one for 16 385 bytes offers nothing; the line of 16 414 bytes is damaged in step 2, before the search, in both, so every answer keeps damaged (1, 16459).
- The run: `target/design2-112/probe.py`, a reader in Python written from sections 6 and 7 for files without a note, on the bytes of a file held in memory, with the pieces of section 6 and the budget of 013. It is a third reader, beside the prototype of iteration 1 and the reader of the review. It can also run as the faulty reader of finding 2, which searches the part of a line in each piece by itself. Output in `target/design2-112/run-1.txt`: 24 rows, no failure. The correct reader gives the expected value of every row, old and new, with the counts of operations of the review’s run for the old ones (1 028, 80, 5, 157). The faulty reader gives the expected value of 20 rows (the three old requests of 59, the three of 60, the six of 69, five old requests of 56, and three searches at the border of SR9 on `D3`, of which two are the ones added to case 56 and the third is the search for 16 385 bytes read forwards) and a wrong one, no entry, for each of the four new rows with a text across a piece. So the four rows tell the two readers apart, and nothing else in the run does.
- The two values of the cases 59 and 60 are also in the review’s own run with both Rust readers (`target/dr1-112/run-big-2.txt`, the lines “across a piece”), which I read and did not run again.

### Beyond the findings

- N5, item 3, names a point that the ruling brings with it and that is for the design of 151: an answer that 151 joins from several calls of the store is read through more than one open, while B19 of 013 and F8.1 of 015 speak of one version and one handle for one request. The note says what holds (a log that grew gives the answer of the later version; a log that is joined is not replaced on the way while N13 holds) and that `internal` for every cut read is the choice that needs no argument. Nothing of the store changes with it.
- “Contracts”, “What 021 gets”, hands the designer of 021 three points: the words “a limit ended the answer” in the comment of `more`; the last sentence of B17, which sends a search with `after` to B15; and that K1 of 013 covers the request schemas only, so whether anything publishes the comments of the answer type is to be looked up.

### What the review confirmed and what changed there

Nothing of the interface changed: `LogStore::read_log`, `LogRead { answer, cut, damaged }`, `DamagedLines`, `LOG_SCAN_LIMIT` and `ReadLogError` are as they were. One documentation comment changed, the one of `LogRead::answer`, as finding 1 asks. No statement that the review checked by a run changed its content: SR2 and BD2 each got a sentence that the findings 2 and 8 ask for, SR9 is new, and section 6 is untouched. The 39 kind A cases that the review confirmed keep every value; seven of them got requests or a name in the last column (10, 40, 46, 53, 56, 59, 60).

### What I could not check

- Nothing was built and no test was run: the design changes no code. `scripts/check.sh` was not run.
- The probe is not the product and not Rust: it does not decode with `LogEntry::decode`, it reads no step state, and it has no note. For the files it reads, `BIG`, `TALL` and `D3`, none of that matters.
- That the standard library’s search of a `str` is linear in the line plus the text (SR9) is taken from its documentation and from the review’s measurement (`target/dr1-112/run-search.txt`), not measured again. The sentence of SR9 on a line that is not UTF-8 is an argument by hand: a search text that is UTF-8 cannot begin inside a character or inside an invalid sequence, so it lies inside one run of valid bytes.
- Nothing on Linux.

### Left behind

Nothing in the source tree. Under the git-ignored `target/design2-112/` of the worktree, 20 KB, which `cargo clean` in the worktree takes: `probe.py`, `run-1.txt` and the empty `run-1.err`. The probe wrote no other file; its two large logs lived in memory. `target/design-112/` (519 MB) and `target/dr1-112/` (132 MB) are those of iteration 1 and of the review and were read only. Nothing was deleted, nothing needs `rm`, and no process of this session is left (`pgrep -fl design2-112` shows none).
