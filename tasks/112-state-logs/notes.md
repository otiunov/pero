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

## Acceptance tests

Step 2a, written from `spec.md` and `test-cases.md` as approved in design review 2, before development and without product code of this task. The branch was first updated with main: merge commit `29a1dae` (main at `9e0a27d`), clean.

### Files

The task adds eleven files, all new, in one new folder, and changes no other file under `tests/acceptance/`:

- `tests/acceptance/tests/state_logs/main.rs`
- `tests/acceptance/tests/state_logs/support.rs`
- `tests/acceptance/tests/state_logs/interface.rs`
- `tests/acceptance/tests/state_logs/attempt.rs`
- `tests/acceptance/tests/state_logs/file.rs`
- `tests/acceptance/tests/state_logs/tail.rs`
- `tests/acceptance/tests/state_logs/forward.rs`
- `tests/acceptance/tests/state_logs/search.rs`
- `tests/acceptance/tests/state_logs/damaged.rs`
- `tests/acceptance/tests/state_logs/scan.rs`
- `tests/acceptance/tests/state_logs/general.rs`

`tests/acceptance/Cargo.toml` is unchanged: the merged targets are found by Cargo as `tests/<name>/main.rs` and have no `[[test]]` lines, and every dependency the target uses (`pero-state`, `pero-contracts`, `pero-wrapper`, `tempfile`, `tokio`) was already there. `Cargo.lock` is unchanged. `main.rs` holds the crate documentation and the modules; `support.rs` holds the conventions of `test-cases.md` (the tree, the step states, `req()` and its builders, the files `E1` to `E4`, `FRAG`, `G0`, `D1` to `D3`, `MANY`, `WIDE`, `BIG`, `ZEROS`, the expected answers and the comparison of the tree before and after a read) and no test.

### Tests

67 tests for the 66 kind A cases: every case is one test that carries its number in its name, and case 26 is two tests. A case with several rows or requests names the row in the failure message.

- `interface.rs`: `case_01_the_names_of_section_5_are_exported_with_their_members_and_variants` (1).
- `attempt.rs`: `case_02_the_log_of_the_one_attempt_is_read_to_its_end` (2), `case_03_an_attempt_that_has_ended_is_said_to_have_ended` (3), `case_04_the_last_attempt_is_read_unless_the_request_names_one` (4), `case_05_an_attempt_that_the_step_does_not_have_is_refused_whatever_lies_at_its_path` (5), `case_06_a_step_without_attempts_has_no_log` (6), `case_07_a_command_without_a_state_is_refused_with_the_place_of_the_state` (7), `case_08_a_step_state_that_cannot_be_read_fails_the_call_as_it_fails_step_state` (8), `case_09_of_two_attempts_with_one_number_the_last_one_is_read` (9), `case_10_a_position_without_an_attempt_is_one_of_the_last_attempt` (10), `case_11_the_log_of_a_hook_is_read_by_its_key` (11), `case_12_the_space_of_the_request_decides_which_log_is_read` (12), `case_13_a_step_that_reuses_an_earlier_run_has_no_log_in_its_run` (13), `case_14_the_log_of_a_finished_run_is_read_without_its_marker` (14).
- `file.rs`: `case_15_a_log_that_is_not_there_yet_is_the_empty_log_while_the_attempt_runs` (15), `case_16_the_empty_log_has_the_one_position_0` (16), `case_17_the_log_of_an_attempt_that_has_ended_is_missed` (17), `case_18_the_file_under_which_the_wrapper_writes_a_log_is_never_looked_at` (18), `case_19_a_file_without_its_whole_header_is_the_empty_log` (19), `case_20_a_file_that_holds_its_header_alone_is_a_log_without_entries` (20), `case_21_a_header_and_a_fragment_are_a_log_without_entries` (21), `case_22_a_file_that_does_not_begin_with_the_header_is_no_log` (22), `case_23_a_log_of_a_newer_format_is_refused_with_the_version_that_was_found` (23), `case_24_a_note_that_is_not_where_the_header_names_it_fails_the_call` (24, rows (a) to (g)), `case_25_a_note_at_the_position_0_is_read_as_every_note` (25), `case_26_a_folder_or_a_link_at_the_place_of_the_log_is_no_file` (26, rows (a), (b), (c)), `case_26_d_a_named_pipe_at_the_place_of_the_log_is_refused_without_being_opened` (26, row (d)), `case_27_a_link_at_a_folder_on_the_way_to_the_log_is_followed` (27).
- `tail.rs`: `case_28_the_limit_of_entries_takes_the_last_entries` (28), `case_29_the_limit_of_bytes_takes_the_last_entries_that_fit` (29), `case_30_the_note_is_an_entry_of_the_tail_with_the_position_that_the_header_names` (30), `case_31_the_entries_after_a_note_carry_the_positions_of_the_whole_log` (31), `case_32_the_fragment_is_in_no_answer_and_moves_no_position` (32), `case_33_the_default_and_the_largest_limits_of_a_tail` (33), `case_34_the_longest_entries_against_the_limit_of_bytes` (34).
- `forward.rs`: `case_35_the_entries_from_a_position_on_up_to_the_limit_or_the_end` (35), `case_36_the_limit_of_bytes_ends_an_answer_before_the_entry_that_does_not_fit` (36), `case_37_a_position_that_is_no_position_of_the_log_is_refused` (37), `case_38_a_position_in_a_log_with_a_note` (38), `case_39_a_position_in_a_log_whose_note_grew` (39), `case_40_a_walk_gives_every_entry_once_and_in_order` (40), `case_41_a_log_is_followed_while_it_grows` (41), `case_42_the_next_of_a_tail_is_a_position_to_follow_from` (42), `case_43_a_position_taken_before_a_drop_of_the_middle_gives_the_note` (43), `case_44_a_position_after_the_dropped_middle_gives_no_note` (44), `case_45_a_follower_over_two_drops_of_the_middle` (45).
- `search.rs`: `case_46_the_search_is_for_the_bytes_of_the_text_inside_the_text_of_one_entry` (46), `case_47_lines_that_do_not_hold_the_text_count_against_no_limit` (47), `case_48_the_note_is_offered_whenever_a_search_passes_it` (48, with the tenth request of finding 10), `case_49_a_search_over_many_lines_ends_at_the_limit_of_entries` (49), `case_50_no_form_of_a_character_is_made_equal_to_another` (50), `case_51_the_store_returns_and_searches_the_text_as_the_wrapper_masked_it` (51), `case_52_no_error_holds_the_search_text` (52).
- `damaged.rs`: `case_53_a_damaged_line_is_passed_over_counted_and_keeps_its_place` (53), `case_54_with_a_search_a_line_that_does_not_hold_the_text_is_not_counted` (54), `case_55_every_kind_of_damaged_line_and_an_entry_as_it_is_in_the_file` (55), `case_56_the_longest_entry_and_a_line_that_is_one_byte_too_long` (56), `case_57_a_log_of_damaged_lines_alone` (57).
- `scan.rs`: `case_58_the_tail_of_a_log_above_the_bound_is_its_last_entries` (58), `case_59_a_search_from_the_start_is_cut_at_the_bound_and_goes_on_from_next` (59), `case_60_a_search_from_the_end_is_cut_when_the_scan_runs_out_before_the_start` (60), `case_61_a_read_forwards_is_cut_only_when_the_scan_ends_before_the_file` (61), `case_62_the_bound_without_a_line_feed` (62).
- `general.rs`: `case_63_no_read_changes_anything_below_the_data_root` (63), `case_64_two_calls_with_equal_requests_give_equal_results` (64), `case_65_the_result_does_not_depend_on_whether_the_call_is_made_on_a_runtime` (65), `case_66_the_messages_of_the_errors_are_those_of_section_5_3` (66).

### Cases left out

None. No case of kind A contradicts the specification, and every expected value of `test-cases.md` is the value that the reference reader below gives.

### The points of design review 2, section 4

1. **Case 26 (d)** is a test of its own, written as case 24 of `config_secrets/reading.rs`: the pipe is made with the command `mkfifo`, as the merged targets do; once for `att(1, false)` and once for `att(1, true)`, each in a new `TMP`, the store and both calls (`req()` and `req().attempt(1).after(0)`) run on a thread that is never joined; the results come through an `mpsc` channel and the test waits for them with `pero_acceptance::wait_for`. Expected is `NotAFile { path: LOG(1) }` for each call, and the tree is the same before and after. A store that opens the pipe fails this test by the watchdog of the harness after 60 seconds and does not hang the target: seen with the seeded faults 13 and 14, where the binary ended with a result after 60.1 seconds and left no process.
2. **Case 51**: `append(&out)` is `LogFile::append` on the value that `LogFile::create` returned, with the bytes that `LogEncoder::push` wrote for a `Mask` of the one value `hunter2`, which is a made-up word and no secret.
3. **Row 24 (g)** is taken, on the word of design review 2: `pero-log 1 gap=45`, the line of e1 and the line of `long` give `NoNote { path: LOG(1), at: 45 }` for both requests. Nothing in the specification speaks against it (FI6).
4. **The optional request of case 48** (finding 10) is taken, on the word of design review 2: `req().search(t)` with `t` of 16 385 times `x` on `one(E3)` gives `[g3@45] next 244`, clean (SR6, SR9).

### The stand-in and how the tests were run

Before development the target cannot be compiled against the real crate: `pero_state` has no `LogStore`, `LogRead`, `ReadLogError`, `DamagedLines` or `LOG_SCAN_LIMIT` yet (seven errors E0432, and nothing else). So the tests were compiled and run in a scratch workspace of my own under the git-ignored `target/accept-112/ws/`:

- `standin/`: a crate with the library name `pero_state` that re-exports the merged `pero-state` and adds the names of section 5 and `impl LogStore for FileStore`, with a reference reader written from sections 6 and 7 of the specification. It is a copy of nothing.
- `accept/`: a crate whose test target `state_logs` has its `path` at the committed `tests/acceptance/tests/state_logs/main.rs`, so what ran is the committed text itself.

Nothing of the stand-in is committed, and the committed tree does not refer to it. What was run, each under a time limit and with its output in a file under `target/accept-112/`:

- In the scratch workspace, `cargo build --offline -p accept112 --tests`: exit 0, no warning. The test binary under `perl -e 'alarm shift; exec @ARGV' 600`: **67 passed, 0 failed**.
- In the scratch workspace, `cargo clippy --offline -p accept112 --tests -- -D warnings` with the `clippy.toml` of the repository: exit 0, nothing reported for the files of the target.
- In the worktree, `cargo fmt --all -- --check`: exit 0.
- In the worktree, `cargo test -p pero-acceptance --locked --no-run --test <name>` for each of the 24 other targets: exit 0. Each of the 24 binaries, run under an alarm: exit 0, 1 651 tests passed, none failed. So the merge and this task break no other target.
- Not run: `cargo build -p pero-acceptance --tests` as a whole and `scripts/check.sh`, which cannot pass until `LogStore` exists; the tests against the product, which does not exist; anything on Linux.

### Run time

The whole target, 67 tests, with the reference reader: 0.97 to 1.02 seconds with the stand-in built with optimization, and 2.4 to 3.0 seconds with it built as a debug build (three runs, at a load average of about 11 on 12 cores). The five tests of `scan.rs` take most of it: the cases 58 to 61 each write `BIG` (72 000 011 bytes, through a `BufWriter`) into their own `TempDir`, and case 62 makes `ZEROS(0)` and `ZEROS(1)` with `set_len`, so they are sparse. The reads of these cases skip the comparison of the tree. The real reader may take longer; nothing in the tests depends on time.

### Seeded faults

The reference reader has 99 switches, each one fault against one statement of the specification, turned on by an environment variable of the scratch build. The list is `target/accept-112/faults.txt`, the results are `target/accept-112/faults-summary-2.txt` and `target/accept-112/faults2/`.

**99 seeded, 95 caught, 4 pass unnoticed.**

- **25, FI6: the byte before the note is not checked** (the note must begin a line: the byte at the position N − 1 of the body is a line feed). Row 24 (e) has such a file, but there the bytes at N are no note either, so the row is refused for the other reason. No kind U or R case covers it. A row that would: `pero-log 1 gap=30`, then `2026-12-10T03:00:02.500Z out X` without a line feed, then the lines of g3 and e4, gives `NoNote { path: LOG(1), at: 30 }` for `req()` and `req().attempt(1).after(0)`. I ran it in the scratch workspace: it passes with the reference reader and fails with fault 25.
- **46, TL2: the part of a line at the start of the scan is examined as a line.** The kind A cases do not see it: with the bound of 64 MiB only a scan of `BIG` from the end begins inside a line, and there either a limit ends the tail long before the start of the scan (case 58) or the part of the line does not hold the search text, so it is neither offered nor counted (case 60). Covered by the unit cases 78 (S4), 79 (scans of 83 and 84 bytes) and 80.
- **73, FW2: a line whose line feed is at `W` counts as within the scan.** It needs a scan that ends exactly at a line feed, and with the bound of 64 MiB no file of the kind A cases has one there. Covered by unit case 79 (`.after(0)` with scans of 44 and 45 bytes).
- **125, DL4: damaged lines after the entry that a limit refused are counted.** In every kind A case with damaged lines and a limit, no damaged line follows the refused entry in the direction of the read. No kind U or R case covers it. Rows that would: on `D2`, `req().limit(1)` gives `[e3@163] next 197`, clean; on the header, e1, e4 and `garbage line`, `req().attempt(1).after(0).limit(1)` gives `[e1@0] next 45 more`, clean. I ran both in the scratch workspace: they pass with the reference reader and fail with fault 125.

The rows for 25 and 125 are not in the committed tests, because they are no cases of `test-cases.md`: they are proposals for the specification review, or for the developer's unit tests.

### Planned tasks

No case is left out or bent for a planned task. What would change the form of a case:

- The cases 58 to 62 hold the bound `LOG_SCAN_LIMIT` of 67 108 864 bytes and the flag `cut` (A1, D2). 021 changes the contract comments of the answer and no behaviour of the store, so it changes none of them; a later change of the bound or of TL5 (finding 9 (d) of review 1, left for the backlog) would change their expected values.
- Case 51 uses `LogFile::create`, `LogFile::append`, `LogEncoder` and `Mask` of `pero-wrapper` as merged. If 123 changes that interface, the case changes its form and not its meaning.
- 151 calls the store and 113 removes run folders; neither changes a case here.

### What did not run on this Mac

Every one of the 67 tests ran here. No case is bound to one system: nothing reports “did not run”, and no test writes to `std::io::stderr()`. The named pipe of case 26 (d) needs the command `mkfifo`, which Linux and macOS both have; without it the test fails and does not pass by skipping. No test needs root, the network, a clock or a sleep.

### Left behind

Nothing in the source tree beyond the eleven files and this section. Under the git-ignored `target/` of the worktree, all of which `cargo clean` in the worktree takes:

- `target/accept-112/` (902 MB): the scratch workspace `ws/` (the stand-in, the crate `accept`, a scratch test file `accept/tests/extra.rs` with the proposed rows), its build output `ws-target/`, the fault list and the script `run-fault.sh`, and the outputs of the builds and runs (`build-*.txt`, `run-*.txt`, `clippy-*.txt`, `fmt-1.txt`, `others*/`, `faults/`, `faults2/`, `faults-summary-*.txt`).
- `target/debug/` (2.0 GB): the build of the 24 other acceptance targets.

The folders `target/design-112/`, `target/design2-112/`, `target/dr1-112/` and `target/dr2-112/` are those of the earlier steps and were not touched. No run hit its time limit, no process was signalled and none is left (`pgrep -fl state_logs` shows none). Nothing was deleted and nothing needs `rm`: every file of a test lived in a `TempDir` that removed itself.

## Development, iteration 1

### What was built, and where

- `crates/pero-state/src/log_store.rs` (new): `LogStore`, `LogRead`, `DamagedLines` and `LOG_SCAN_LIMIT`, as section 5 of the specification writes them.
- `crates/pero-state/src/error.rs`: `ReadLogError` with the variants, fields and messages of section 5.3, and the private `missing_attempt`.
- `crates/pero-state/src/file/logs.rs` (new): `impl LogStore for FileStore` and the reading. On the calling thread: the step state (through `read_step`, the reader of `RunStore::step_state`), the choice of the attempt, the path from the layout. Then one call of `blocking::off_thread` with a closure that owns the path and a private value `Ask` (attempt number, `ended`, `after`, the two limits, the search) and nothing of the store or of the request. The private function `read(io, path, ask, scan_limit)` makes operations 2 and later of section 6; the store passes `LOG_SCAN_LIMIT`, the unit cases 78 to 80 pass their own bound.
- `crates/pero-state/src/file/io.rs`: the helpers `open` (one operation: `File::open` and the kind and size from the handle) and `read_at` (`read_exact_at`, so a file that became shorter gives `UnexpectedEof`); under `cfg(test)` the action `Io::before(n, action)`; the private function `entry_name`, which `each_entry` now calls, with the unit test of case 85 in a test module of that file.
- `crates/pero-state/src/file.rs` (one module line), `src/lib.rs` (the re-exports and the crate documentation), `src/file/blocking.rs` (the comment at its head).
- `crates/pero-state/src/file/logs/tests.rs` (new): 24 unit tests. `crates/pero-state/src/file/history/tests.rs`: the three tests of section 10.
- `docs/open-questions.md`: three entries at the end of `## 112-state-logs`.

No manifest and no lock file changed. No file outside section 11 of the specification changed.

### How the reading works

- The scan reads pieces of at most 65 536 bytes into one buffer. From the end it looks for line feeds backwards in each piece; forwards it looks for them forwards. A line that lies inside one piece is examined as a slice of the buffer, without a copy. Of a line that lies in two pieces the first part seen is kept in a `Partial` (at most 16 413 bytes; of a longer line only the length is kept and the bytes are dropped), and the line is joined once when its other end is found. So a line is always examined, searched and decoded as one line, wherever a piece ends (SR2), and the memory beside the answer is the piece, the kept part and the joined line (BD2).
- The examining is the order of section 6, step 8, in `Examining::examine`: the note by its offset `N`, the length, the search on the bytes from the offset 29 on, the decoding.
- The search (`holds`) goes over the runs of valid UTF-8 of the bytes with `<[u8]>::utf8_chunks` and searches each run that is at least as long as the text with `str::contains` (SR9). A search text of more than 16 384 bytes becomes `Search::InNoLine` on the calling thread and is not copied; the empty text and `None` are `Search::None`.
- No index, no slice that can panic and no plain arithmetic in the product code: offsets are `u64` with `saturating_*` and `checked_*`, lengths are converted with two small functions, parts of a buffer are taken with `get`.

### Where the specification was read one way among several

1. **A missing log of an ended attempt with `after` not 0** is `NoLog`, not `NotAPosition`: FI3 decides before FI4. No case holds it. Entry in `docs/open-questions.md`.
2. **A line of fewer than 29 bytes under a search** has no text, so it is passed over and not counted (step 3; case 54 expects it). Entry in `docs/open-questions.md`.
3. **The action of D16** counts from the moment it is given (`Io::before` starts the count again and leaves the failure switch). Entry in `docs/open-questions.md`.
4. **The note is offered from the read of step 6.** The line at `N` is not decoded a second time when the scan passes it: FI6 has read and decoded exactly those bytes through the same handle. Step 2 (the length) never applies to it, because FI6 holds its line feed within 83 bytes.
5. **TL2 by its letter:** with `W0` above `H`, a line that starts exactly at `W0` is not within the scan, because the line feed before it is not. The part of a line at the start of such a scan is dropped and never counted, also when it is longer than an entry (DL4, “a line outside the scan”). Unit case 79 (scans of 83 and 84 bytes) holds it.
6. **`NoLineEnd` keeps the number 67108864 in its message** also when a unit test passes a smaller bound to the private function: the message is the one of section 5.3, and the store never passes another bound.
7. **The open is one operation** although it is two calls of the system (`open`, then the kind and size from the handle), as L4 words it. A failure of the second is `StorageError::Read` too.
8. **Where the unit test of case 85 lives:** in a test module inside `src/file/io.rs`, because the function is private to that file. The older test `a_name_that_is_not_utf_8_is_written_with_the_replacement_character` of `history/tests.rs` is left as it is: section 11 lets this task change three tests of that file and no other.

### The backlog of 114 (code review 1, four P3)

- **Finding 1, closed.** `a_document_that_is_gone_at_the_read_is_taken_as_nothing_there` now has the document at the look and removes it with the action directly before the read, once through `listed_document` (2 operations counted) and once through `examine_history` (3 operations: the look, the read, the look at the folder). What it expects of the listing is what it expected.
- **Finding 2, closed.** (a) Case 53 fails with `panic!` on Linux when the file system refuses the name, and elsewhere writes its line with `writeln!` to `std::io::stderr()`; `cargo test -p pero-state case_53` without `--nocapture` shows `case 53 DID NOT RUN ...` on this Mac. (b) `each_entry` converts a name through `entry_name`, and the unit test of case 85 hands it `FF 78` and `2E FF`.
- **Finding 3, closed.** `the_page_is_the_same_on_a_runtime_and_outside_one` builds its runtime with `build_local`; unit case 82 of this task does the same.
- **Finding 4** was closed by the design. The findings 2 and 3 of code review 1 of 111 are left in the backlog, as the design says.

### The four seeded faults that pass the frozen tests

Each was seeded by hand into `src/file/logs.rs` (the script `target/dev1-112/fault.sh`), the unit tests were run under an alarm, and the file was restored with `git checkout --`.

| Fault | Seeded as | Unit tests that fail |
| --- | --- | --- |
| 46 (TL2) | the part of a line at the start of the scan is examined as a line | cases 78, 79, 80 |
| 73 (FW2) | the scan forwards is one byte longer, so a line feed at `W` counts | case 79 |
| 25 (FI6) | the byte before the note is not checked | `a_note_that_does_not_begin_a_line_is_not_at_its_place` |
| 125 (DL4) | the examining goes on after the refused entry and counts | `a_damaged_line_after_the_refused_entry_is_not_counted`, and case 69 |

The expected values of the two new tests were derived from FI6 and DL4 and agree with the rows of the acceptance test author. For 25: `pero-log 1 gap=30`, 30 bytes of a line without a line feed, then the lines of g3 and e4, gives `NoNote` with the position 30, for the tail and from 0; the same bytes with the line feed (gap=31) are a log of two entries. For 125: on `D2`, `limit` 1 from the end gives `[e3@163] next 197`, clean, and `limit` 3 gives the three entries with damaged (3, 45); on the header, e1, e4 and `garbage line`, `after` 0 with `limit` 1 gives `[e1@0] next 45 more`, clean, and without the limit damaged (1, 90).

### Results of the runs

All in the worktree, on macOS, with a time limit; outputs under `target/dev1-112/`. No run hit its limit.

- `scripts/check.sh`: exit 0, “all checks passed”; 2 334 tests passed, none failed (main has 2 242; plus the 67 of `state_logs` and 25 new unit tests).
- The unit tests of `pero-state`, the built binary under an alarm: 89 passed (64 before).
- `state_logs`, the built binary under an alarm, its first runs against the product: 67 passed, six times (the first run and five more). Run time 2.14 to 2.42 seconds for the whole target in a debug build; no test passed only sometimes. No frozen test contradicts the specification.
- `state_runs` 76, `state_workflows` 95, `state_history` 62, `wrapper_logs` 25, `wrapper_logs_pure` 49, `skeleton` 43: all passed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0. `cargo build --workspace --locked`: exit 0. `cargo fmt --all -- --check`: exit 0.
- `git diff --exit-code 1c331a6f56914f3028fd2daf10da4fd04742386f HEAD -- tests/acceptance/tests/state_logs`: empty. `git diff --name-status origin/main...HEAD -- tests/acceptance/`: the 11 files. The diff of command 101 (manifests, the lock file, contracts, platform, wrapper): empty.
- Not run: anything on Linux. Case 53 of 114 gets its verdict only there; the Linux-target linter passed, and no test ran on Linux.

### For the reviewer

- The frozen target passed at its first run, so nothing in the tests told the code apart from the stand-in but the four faults above; the unit tests were checked against those by seeding.
- `Io` holds the action in a `RefCell` under `cfg(test)` only; a build without `cfg(test)` has neither the switch nor the action.
- A1 and the open P3 findings of design review 2 (9 (d), 10, 11) are untouched: `cut` is as TL5 says, also for a tail that is full by the count of entries (unit case 79, `.limit(2)` with a scan of 100).

### Left behind

Nothing in the source tree. Under the git-ignored `target/dev1-112/` of the worktree, which `cargo clean` takes: the outputs of the builds and runs, the lists `accbin.txt` and `bins.txt`, and the script `fault.sh`. Nothing was deleted and nothing needs `rm`; the tests' files lived in `TempDir`s. No process is left: `pgrep -fl 'state_logs|/out/pero_state-'` shows none, and no process was signalled.

## Publish

- Published head: this commit, whose parent is 8732cab (code review 1 and integration 1 approved). No code and no test changed.
- Merge of main: not needed. `origin/main` was 9e0a27d after `git fetch` and is an ancestor of the branch.
- `scripts/check.sh`, whole, on macOS: exit 0, “all checks passed”; 2 334 tests passed, none failed, none ignored, in 57 test targets. `state_logs`: 67 passed.
- `cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings`: exit 0. `cargo build --workspace --locked`: exit 0.
- Freeze: `git diff --exit-code 1c331a6f56914f3028fd2daf10da4fd04742386f HEAD -- tests/acceptance/tests/state_logs` is empty; `git diff --name-status origin/main...HEAD -- tests/acceptance/` lists only the 11 files of that folder.
- On macOS three tests print that they did not run with a name that is not UTF-8, because the file system refuses such a name: case 26 of `config_sources`, a unit test of the scan in `pero-config`, and case 53 of 114 in `pero-state`. Nothing has run on Linux before the check of the pull request.
- Left behind: the outputs under the git-ignored `target/publish-112/` of the worktree, which `cargo clean` takes. Nothing was deleted.
