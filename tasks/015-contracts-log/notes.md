# 015-contracts-log: notes

## Design, pass 1, iteration 1

Written: `spec.md`, `test-cases.md`, and the section `## 015-contracts-log` of `docs/open-questions.md` with the assumptions A1 to A12.

The three points that the main session asked this design to settle:

| Point | Decision | In `spec.md` |
| --- | --- | --- |
| Where the code lives | A new module `pero_contracts::step_log`, in the folder `crates/pero-contracts/src/step_log/`. `src/lib.rs` gets four lines: `pub mod step_log;` and three lines of documentation | L1, sections 3 and 4 |
| Does 013 depend on this task | Yes. The answers of the log commands carry entries with their parts, as `LogEntry`, and the position as `LogPosition` | L2, section 10 |
| Which task defines a position in a log | This one: `LogPosition`, the number of bytes of the lines of output written before that point, whether or not they are still in the file; `LogMap` turns it into an offset | L3, sections 5.1, 5.4 and 5.8 |

Change that the board needs: `013-contracts-api` gets 015 in “Depends on”. 112 and 121 already depend on 015. No new task is proposed.

What goes beyond the literal board line, “the format of a step log line”, each as an assumption:

- The file has a header line with the format version (A3).
- The note that stands for a dropped middle, and the place of it in the header (A7).
- The position in a log and the arithmetic between positions and offsets (A8).
- The JSON form and the schema of an entry, because 013 carries entries in API answers (A9).
- A longest entry of 16 384 bytes of text, with a mark for the continuation of a longer line (A5).

Shared files: only `crates/pero-contracts/src/lib.rs` changes, by four added lines. `crates/pero-contracts/Cargo.toml`, the root `Cargo.toml`, `Cargo.lock` and `tests/acceptance/Cargo.toml` stay as they are; the module does not need `serde_json` outside tests. Checked in the worktrees of 011 and 012, read-only: neither branch changes `src/lib.rs`.

### How the behaviour was checked

Every statement of section 6 of the specification and every case of kind A or U in `test-cases.md` was run against a throwaway implementation of the whole interface, on the pinned toolchain, offline. `tests/cases.rs` of that package has one test per case, with the number of the case in its name: 59 tests, for the cases 1 and 3 to 60. All pass. The examples E1 to E4 and C1 to C3 in `spec.md` were compared with the constants of those tests, byte for byte, by a script; the two lines that end with a space are the lines of e6 in E3 and E4, and they are meant to.

The linter passes on the throwaway library with the lint levels of the workspace (`unwrap_used`, `expect_used`, `panic` and the others denied) and the `clippy.toml` of the repository, so the interface can be built within the code rules.

What the checks found, all recorded in the specification:

- `serde`’s derived readers accept an entry, a line and a note given as a list of the members in order, and a stream given as an object with one member (statement J6: not part of the contract).
- A documentation comment on the variants of `LogStream` changes the shape of its schema to a `oneOf` list with `const` (statement K2 allows both shapes).
- `Timestamp` does not read the second 60, and with that every line that `decode` accepts has exactly one byte form (statement R2). Checked by changing every byte of four lines and of two headers to every value: 2708 changed lines and 48 changed headers were still accepted, and each encodes back to itself.
- The schema of `LogPosition` is written in place also inside an `Option`, as `"type": ["string", "null"]` with the pattern.
- `cargo test … -- case_57_ case_58_ case_59_ case_60_` runs the tests that match any of the four filters, which is what case 61 relies on.

### Scratch files

The throwaway implementation is the package in `target/design-015/` of this worktree: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `src/lib.rs`, `src/experiment.rs` (an abandoned experiment that is not compiled) and the tests `tests/cases.rs`, `tests/explore.rs`, `tests/more.rs`, `tests/schemas.rs` and `tests/lists.rs`. `target/` is ignored by git, so nothing of it is in a commit. It is not a leftover that needs `rm`: `cargo clean` at the root of the worktree removes `target/` with everything in it. Its own build output was removed with `cargo clean` inside that folder.

To run it again: `cargo test --offline` in `target/design-015/`.

## Design, iteration 2

Answers `design-review-1.md` (changes requested: two P2, five P3). Changed: `spec.md`, `test-cases.md`, and `docs/open-questions.md`, which got the assumptions A13 and A14. The format, the types and the functions are as the review found them.

### The findings, one by one

| Finding | Level | What was done | Where |
| --- | --- | --- | --- |
| 1. How a log file changes over time is advice, not part of the contract | P2 | Resolved. New statement F7, next to F6, with the rules of the writer over time: the header is the first thing in the file (F7.1); a file changes only by bytes appended at its end or by a new file that takes its place as a whole, and no byte in a file is ever changed or removed (F7.2); an entry that was cut short can only be completed (F7.3); the replacement is written whole under another name and gets the name of the log by one rename, the new file keeps F6 and F5 holds between the two (F7.4); nothing but the writer changes a log, and a log is removed only as a whole file (F7.5). New statement F8 says what that gives a reader and what the reader’s own part is: one handle for one request (F8.1), only a position is carried from one version to a later one (F8.2), and what a follower gets (F8.3). The sentence for 112 now follows from F8.1. New assumption A13: a log is not a state file of the concept’s table; the rule “writes go through a temporary file and a rename” is knowingly not applied to an append, with the reason; F4, F7.1 and F7.2 stand in for “a half-written file never exists”; the drop of the middle is the one write that follows the rule. New decision L18 | `spec.md`: section 2 (L18), section 6 (F7, F8), section 7 (one sentence: E1 to E4 as versions), section 10 (the notes for 112, 121 and 230 point to the statements), section 11 (A13). `docs/open-questions.md`: A13 |
| 2. Nothing in the contract keeps a secret from being split between two entries | P2 | Resolved. New rule F6.8. Who: the writer of the file, which is the wrapper. How: it masks the output of each stream as one run of bytes, before it cuts it into lines and into entries, never one entry at a time; while the last bytes it has read may be the beginning of a secret value it puts them into no entry. Bounded memory: what it holds back is always fewer bytes than the longest secret value has. The rule names the four borders that must not let a secret through: inside an entry, the cut between two entries of a line, a line feed inside a secret value, and two reads from the command. L8 is corrected: of a line that does not end the wrapper holds one entry and, in front of the cut, what the mask holds back. New decision L19 and new assumption A14. The advice for 121 became a pointer to F6.8, with the four tests that 121 owes to it | `spec.md`: section 2 (L8, L19), section 6 (F6.8), section 10 (121; 151 to 153 and 161), section 11 (A14). `docs/open-questions.md`: A14 |
| 3. A file whose header is not written yet | P3 | Resolved, because F7.1 has to say what the first write is anyway. It cost two sentences there and one clause each in sections 5.1 and 5.9: until the line feed of the header is in the file, the file has no line feed and fewer than `MAX_HEADER_LEN` bytes, and it is a log without entries whose end is the position 0. `LogHeader::decode`, H4 and the steps of section 5.9 are unchanged: the procedure is for a file that has its header. No function is involved, so there is no test case | `spec.md`: F7.1, sections 5.1 and 5.9 (first paragraph), section 10 (112) |
| 4. The comment of `continued` is narrower than the format | P3 | Resolved, in two documentation comments: `LogLine` is “one line that the command wrote, or one part of such a line”, and `continued` says that the two entries are parts of one line of output and leaves other reasons for ending an entry early to the writer. The note for 121 names the case of a line written out early and says that F6.8 still holds then | `spec.md`: section 5.5, section 10 (121) |
| 5. `offset_of` for a note of 0 bytes | P3 | Resolved by the second of the two ways the review offers, which needs no test: for a note of 0 bytes, which `encode` refuses and no file holds, which of the two offsets `offset_of` returns for `p = a` is not part of the contract; G1 holds | `spec.md`: M2 |
| 6. Four consequences that the notes for 013, 112 and 161 leave out | P3 | Carried into section 10, from where the main session passes them on: the limit of one answer counts bytes (013, 112); a note has a position below the one the follower sent, and the position alone is no key for an entry (013; 151 to 153 and 161); how much one follower missed is exact in bytes (013); a search does not find a text across the cut between two entries (013, 112) | `spec.md`: section 10 |
| 7. The table of section 8 will be out of date | P3 | Resolved: the table and section 3 say that this task does not touch the `serde_json` line, wherever it stands, and does not move it back once 011 or 012 is merged | `spec.md`: sections 3 and 8 |

No P3 is left for the backlog. The main session asked that a P3 be resolved only where it costs a sentence and opens no new question: findings 4, 5 and 7 are a sentence or two each, finding 3 is settled inside the statement that finding 1 needs anyway, and finding 6 is notes for other tasks.

For the main session: the board change is the one of iteration 1, `013-contracts-api` gets 015 in “Depends on”. The notes to pass on are in section 10 of the specification, for 013, 112, 121, 151 to 153, 161, 230, and for the tasks that name files (110, 112, 120, 200). For 121 two of them are rules and not advice: F6.8 and F7. For 112 one is: F8.1.

### Did a type, a function or a test case change

The review expects that none does. Checked statement by statement:

- No type, no signature, no constant, no error and no behaviour of any function changed. Two documentation comments were reworded (finding 4).
- F6.8 cannot be checked through this module: it masks nothing and knows no secret value. No case; the tests belong to 121.
- F7 is about what the writer does to a file over time. No function of the module opens or changes a file. No case.
- F8.1, one handle for one request, is the reader’s part and needs a file. No case here; it is for 112.
- F8.2 and F8.3 can be checked through the public interface, with the procedure of section 5.9 run over E1 to E4 as versions of one log. So they got cases: **68 for F8.2 and 67 for F8.3, both of kind A**. Before, cases 41 to 44 checked the pieces, but no case gave the position that one version returned to a later version.
- X3 now asks that the module documentation gives the rules of F6, F7 and F8.1 in short, so that the rules are in the contracts crate and not only in this folder. **Case 62, of kind R, got one sentence** for it.
- The sentence in M2 (finding 5) takes something out of the contract, and F7.1 (finding 3) involves no function. No case.

No existing case of kind A, U or C changed, and no number moved. The file now has 68 cases: 57 of kind A, 4 of kind U, 4 of kind C and 3 of kind R.

### How the new statements were checked

A new test file of the throwaway implementation, `target/design-015/tests/iteration2.rs`, with four tests. The implementation itself, `src/lib.rs`, was not changed.

- Cases 67 and 68 as they are written in `test-cases.md`. Both pass.
- F8.2 and F8.3 on 60 logs of 4 000 entries each, written by a writer that keeps F6 and F7 and drops the middle more than 200 times in all; some drops take entries from the head, and some take the whole tail. Six followers read each log at different rates, some reads ending in a half-written entry. Every run is checked against the three points of F8.3: the position does not go back; the lines returned are exactly the lines from the position given up to the position returned that are not in the dropped part of that version; the note is returned exactly when a line is left out, and a note that comes again has larger numbers. Positions taken from earlier versions are accepted by later ones. It passes.
- One thing the simulation showed, which is within the format and for 121 to know: a drop may take the entry that was just appended, and then even a follower that reads after every entry gets a note.

All 71 tests of the package pass with `cargo test --offline` in `target/design-015/`; the 59 of `tests/cases.rs` are unchanged. The simulation takes about half a minute.

### Scratch files

Added under `target/design-015/`: `tests/iteration2.rs` and `scratch/section10.py`, a helper that replaced the notes of section 10. `target/` is ignored by git, so neither is in a commit, and `cargo clean` at the root of the worktree removes both. The build output of the package was removed again with `cargo clean` inside that folder. Nothing needs `rm`.

## Design review 2

Written: `design-review-2.md`. Verdict: approved; three P3 findings for the backlog.

### Scratch files

Added under `target/review-015/`, next to the probe of review 1: `tests/handles.rs` and `tests/masking.rs`, and an empty folder `tmp/`, in which the handle probe creates and removes its files. `target/` is ignored by git, so nothing of it is in a commit, and `cargo clean` at the root of the worktree removes all of it. The build output of `target/review-015/` and of `target/design-015/` was removed with `cargo clean` inside them.

To run the probes again: `cargo test --offline` in `target/review-015/`.

### Leftover that needs `rm`

- `/var/folders/mz/nygtq4y91z9c06h2r53k5rkr0000gp/T/pero-review-015-58845-handles-6`: a folder in the system temp directory that holds one file, `step.log`, of 10 bytes. The first run of the handle probe created it and then failed on a mistake in the probe itself, before it removed the folder. None of the commands of “Cleanup” in `CLAUDE.md` removes it, so it stays; the system clears that directory in time. The probe now works under `target/review-015/tmp/` and removes its folders also when a test fails.
